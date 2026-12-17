//! Native macOS Trackpad Multitouch Engine via dynamically loaded `MultitouchSupport.framework`.
//! Powers Three-Finger Middle Click and Edge/Corner Trackpad Gestures with zero third-party deps.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Debug, serde::Serialize)]
pub struct CleanTouchContact {
    pub id: i32,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub major_axis: f32,
    pub minor_axis: f32,
    pub angle: f32,
}

type CleanTouchCallback = Arc<dyn Fn(Vec<CleanTouchContact>) + Send + Sync>;
static CLEAN_TOUCH_LISTENER: OnceLock<Mutex<Option<CleanTouchCallback>>> = OnceLock::new();

/// Registers a callback that receives live raw trackpad finger/cloth contacts during Clean Mode.
pub fn set_clean_mode_touch_listener<F>(cb: F)
where
    F: Fn(Vec<CleanTouchContact>) + Send + Sync + 'static,
{
    let lock = CLEAN_TOUCH_LISTENER.get_or_init(|| Mutex::new(None));
    *lock.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(cb));
}

#[cfg(target_os = "macos")]
fn emit_clean_touches(contacts: Vec<CleanTouchContact>) {
    if let Some(lock) = CLEAN_TOUCH_LISTENER.get() {
        if let Ok(guard) = lock.try_lock() {
            if let Some(cb) = guard.as_ref() {
                cb(contacts);
            }
        }
    }
}

#[derive(Clone)]
pub struct MultitouchFlags {
    pub middle_click: Arc<AtomicBool>,
    pub gestures_enabled: Arc<AtomicBool>,
    pub right_edge_volume: Arc<AtomicBool>,
    pub left_edge_brightness: Arc<AtomicBool>,
    pub corner_play_pause: Arc<AtomicBool>,
    pub top_right_mute: Arc<AtomicBool>,
    pub clean_mode_active: Arc<AtomicBool>,
}

impl Default for MultitouchFlags {
    fn default() -> Self {
        Self {
            middle_click: Arc::new(AtomicBool::new(false)),
            gestures_enabled: Arc::new(AtomicBool::new(false)),
            right_edge_volume: Arc::new(AtomicBool::new(true)),
            left_edge_brightness: Arc::new(AtomicBool::new(true)),
            corner_play_pause: Arc::new(AtomicBool::new(true)),
            top_right_mute: Arc::new(AtomicBool::new(true)),
            clean_mode_active: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[cfg(target_os = "macos")]
mod mt_impl {
    use super::MultitouchFlags;
    use std::ffi::{c_void, CString};
    use std::sync::atomic::Ordering;
    use std::sync::{Mutex, OnceLock};
    use std::time::Instant;

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct MtPoint {
        x: f32,
        y: f32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct MtVector {
        pos: MtPoint,
        vel: MtPoint,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct MtFinger {
        frame: i32,
        timestamp: f64,
        identifier: i32,
        state: i32,
        foo3: i32,
        foo4: i32,
        normalized: MtVector,
        size: f32,
        zero1: i32,
        angle: f32,
        major_axis: f32,
        minor_axis: f32,
        mm: MtVector,
        zero2: [i32; 2],
        unk2: f32,
    }

    type MtDeviceRef = *mut c_void;
    type MtContactCallback = extern "C" fn(MtDeviceRef, *const MtFinger, i32, f64, i32) -> i32;

    extern "C" {
        fn dlopen(filename: *const i8, flag: i32) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const i8) -> *mut c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFArrayGetCount(the_array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(the_array: *const c_void, idx: isize) -> *const c_void;
    }

    struct GestureTracker {
        flags: MultitouchFlags,
        // 3-finger tap state
        three_finger_start: Option<(Instant, f32, f32)>,
        max_fingers_in_touch: i32,
        // Single-finger edge slide state
        last_edge_y: Option<f32>,
        accum_edge_dy: f32,
        last_action_at: Instant,
        // Corner tap state
        last_corner_tap: Option<(Instant, &'static str)>,
        corner_touch_start: Option<(Instant, &'static str)>,
        // Clean mode touch stream throttling
        last_clean_emit_at: Instant,
        last_clean_non_empty: bool,
    }

    static TRACKER: OnceLock<Mutex<GestureTracker>> = OnceLock::new();

    extern "C" fn contact_callback(
        _device: MtDeviceRef,
        data: *const MtFinger,
        n_fingers: i32,
        _timestamp: f64,
        _frame: i32,
    ) -> i32 {
        let Some(lock) = TRACKER.get() else {
            return 0;
        };
        let Ok(mut st) = lock.try_lock() else {
            return 0;
        };

        let clean_on = st.flags.clean_mode_active.load(Ordering::Relaxed);
        let middle_on = st.flags.middle_click.load(Ordering::Relaxed);
        let gestures_on = st.flags.gestures_enabled.load(Ordering::Relaxed);
        if !clean_on && !middle_on && !gestures_on {
            return 0;
        }

        let fingers: &[MtFinger] = if data.is_null() || n_fingers <= 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(data, n_fingers as usize) }
        };

        // Active touching fingers (state 1..=6 cover touching/active contacts across macOS versions)
        let active: Vec<&MtFinger> = fingers
            .iter()
            .filter(|f| (1..=6).contains(&f.state) && f.size > 0.0)
            .collect();
        let count = active.len() as i32;
        let now = Instant::now();

        // While Clean Mode is active, stream raw trackpad contact positions to the wipe canvas
        // and suppress all normal trackpad gestures (volume/brightness/middle-click/play-pause).
        if clean_on {
            let should_emit = if count > 0 {
                now.duration_since(st.last_clean_emit_at).as_millis() >= 16
            } else {
                st.last_clean_non_empty
            };
            if should_emit {
                st.last_clean_emit_at = now;
                st.last_clean_non_empty = count > 0;
                let contacts: Vec<super::CleanTouchContact> = active
                    .iter()
                    .map(|f| super::CleanTouchContact {
                        id: f.identifier,
                        x: f.normalized.pos.x.clamp(0.0, 1.0),
                        // MultitouchSupport y=0 is bottom, y=1 is top -> flip to top-down UI coords
                        y: (1.0 - f.normalized.pos.y).clamp(0.0, 1.0),
                        size: f.size,
                        major_axis: f.major_axis,
                        minor_axis: f.minor_axis,
                        angle: f.angle,
                    })
                    .collect();
                super::emit_clean_touches(contacts);
            }
            st.max_fingers_in_touch = 0;
            st.three_finger_start = None;
            st.last_edge_y = None;
            st.accum_edge_dy = 0.0;
            st.corner_touch_start = None;
            return 0;
        }

        if count > st.max_fingers_in_touch {
            st.max_fingers_in_touch = count;
        }

        // --- 1. Three-Finger Tap -> Middle Click ---
        if middle_on {
            if count == 3 && st.three_finger_start.is_none() {
                let avg_x = active.iter().map(|f| f.normalized.pos.x).sum::<f32>() / 3.0;
                let avg_y = active.iter().map(|f| f.normalized.pos.y).sum::<f32>() / 3.0;
                st.three_finger_start = Some((now, avg_x, avg_y));
            } else if count == 0 {
                if let Some((started, sx, sy)) = st.three_finger_start.take() {
                    let elapsed = now.duration_since(started).as_millis();
                    let _ = (sx, sy);
                    if st.max_fingers_in_touch == 3 && (15..=290).contains(&elapsed) {
                        std::thread::spawn(|| {
                            crate::events::post_middle_click();
                        });
                    }
                }
            }
        }

        // --- 2. Trackpad Edge Slides & Corner Double-Taps ---
        if gestures_on {
            if count == 1 {
                let p = active[0].normalized.pos;
                // Right edge vertical slide -> Volume
                if p.x > 0.90 && st.flags.right_edge_volume.load(Ordering::Relaxed) {
                    if let Some(prev_y) = st.last_edge_y {
                        st.accum_edge_dy += p.y - prev_y;
                        if st.accum_edge_dy.abs() >= 0.055
                            && now.duration_since(st.last_action_at).as_millis() > 75
                        {
                            let up = st.accum_edge_dy > 0.0;
                            st.accum_edge_dy = 0.0;
                            st.last_action_at = now;
                            std::thread::spawn(move || {
                                if let Ok(v) = crate::audio::get_volume_state() {
                                    let next = if up {
                                        v.output_volume.saturating_add(5).min(100)
                                    } else {
                                        v.output_volume.saturating_sub(5)
                                    };
                                    let _ = crate::audio::set_output_volume(next);
                                }
                            });
                        }
                    }
                    st.last_edge_y = Some(p.y);
                } else if p.x < 0.10 && st.flags.left_edge_brightness.load(Ordering::Relaxed) {
                    // Left edge vertical slide -> Brightness
                    if let Some(prev_y) = st.last_edge_y {
                        st.accum_edge_dy += p.y - prev_y;
                        if st.accum_edge_dy.abs() >= 0.075
                            && now.duration_since(st.last_action_at).as_millis() > 110
                        {
                            let up = st.accum_edge_dy > 0.0;
                            st.accum_edge_dy = 0.0;
                            st.last_action_at = now;
                            std::thread::spawn(move || {
                                let _ = crate::displays::nudge_brightness(up);
                            });
                        }
                    }
                    st.last_edge_y = Some(p.y);
                } else {
                    st.last_edge_y = None;
                    st.accum_edge_dy = 0.0;
                }

                // Track corner taps (top-right = mute, top-left = play/pause)
                if st.corner_touch_start.is_none() {
                    if p.x > 0.86 && p.y > 0.84 {
                        st.corner_touch_start = Some((now, "top_right"));
                    } else if p.x < 0.14 && p.y > 0.84 {
                        st.corner_touch_start = Some((now, "top_left"));
                    }
                }
            } else if count == 0 {
                st.last_edge_y = None;
                st.accum_edge_dy = 0.0;

                if let Some((start, corner)) = st.corner_touch_start.take() {
                    if st.max_fingers_in_touch == 1 && now.duration_since(start).as_millis() < 220 {
                        if let Some((prev_t, prev_corner)) = st.last_corner_tap {
                            if prev_corner == corner && now.duration_since(prev_t).as_millis() < 420 {
                                st.last_corner_tap = None;
                                if corner == "top_right"
                                    && st.flags.top_right_mute.load(Ordering::Relaxed)
                                {
                                    std::thread::spawn(|| {
                                        if let Ok(v) = crate::audio::get_volume_state() {
                                            let _ = crate::audio::set_output_muted(!v.output_muted);
                                        }
                                    });
                                } else if corner == "top_left"
                                    && st.flags.corner_play_pause.load(Ordering::Relaxed)
                                {
                                    std::thread::spawn(|| {
                                        let _ = crate::audio::media_command("play_pause");
                                    });
                                }
                            } else {
                                st.last_corner_tap = Some((now, corner));
                            }
                        } else {
                            st.last_corner_tap = Some((now, corner));
                        }
                    }
                }
            }
        }

        if count == 0 {
            st.max_fingers_in_touch = 0;
        }
        0
    }

    pub fn start(flags: MultitouchFlags) -> bool {
        let _ = TRACKER.set(Mutex::new(GestureTracker {
            flags,
            three_finger_start: None,
            max_fingers_in_touch: 0,
            last_edge_y: None,
            accum_edge_dy: 0.0,
            last_action_at: Instant::now(),
            last_corner_tap: None,
            corner_touch_start: None,
            last_clean_emit_at: Instant::now(),
            last_clean_non_empty: false,
        }));

        let path = CString::new(
            "/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport",
        )
        .unwrap();
        let handle = unsafe { dlopen(path.as_ptr(), 2) };
        if handle.is_null() {
            return false;
        }

        let sym = |name: &str| -> *mut c_void {
            let c = CString::new(name).unwrap();
            unsafe { dlsym(handle, c.as_ptr()) }
        };

        let create_list_ptr = sym("MTDeviceCreateList");
        let register_ptr = sym("MTRegisterContactFrameCallback");
        let start_ptr = sym("MTDeviceStart");
        if create_list_ptr.is_null() || register_ptr.is_null() || start_ptr.is_null() {
            return false;
        }

        let mt_create_list: extern "C" fn() -> *const c_void =
            unsafe { std::mem::transmute(create_list_ptr) };
        let mt_register: extern "C" fn(MtDeviceRef, MtContactCallback) =
            unsafe { std::mem::transmute(register_ptr) };
        let mt_start: extern "C" fn(MtDeviceRef, i32) =
            unsafe { std::mem::transmute(start_ptr) };

        let list = mt_create_list();
        if list.is_null() {
            return false;
        }
        let count = unsafe { CFArrayGetCount(list) };
        if count <= 0 {
            return false;
        }

        for i in 0..count {
            let dev = unsafe { CFArrayGetValueAtIndex(list, i) as MtDeviceRef };
            if !dev.is_null() {
                mt_register(dev, contact_callback);
                mt_start(dev, 0);
            }
        }
        true
    }
}

/// Starts the native macOS MultitouchSupport listener on all built-in/external trackpads.
pub fn start_multitouch_engine(flags: MultitouchFlags) -> bool {
    #[cfg(target_os = "macos")]
    {
        mt_impl::start(flags)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = flags;
        false
    }
}
