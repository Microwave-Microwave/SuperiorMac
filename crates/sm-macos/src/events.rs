use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

#[derive(Clone, Debug, serde::Serialize)]
pub struct CleanModeKeyEvent {
    pub keycode: i64,
    pub is_up: bool,
    pub unlock_triggered: bool,
}

type CleanKeyCallback = Arc<dyn Fn(CleanModeKeyEvent) + Send + Sync>;
static CLEAN_KEY_LISTENER: OnceLock<Mutex<Option<CleanKeyCallback>>> = OnceLock::new();

/// Registers a callback that receives every intercepted hardware keycode while Clean Mode is active.
pub fn set_clean_mode_key_listener<F>(cb: F)
where
    F: Fn(CleanModeKeyEvent) + Send + Sync + 'static,
{
    let lock = CLEAN_KEY_LISTENER.get_or_init(|| Mutex::new(None));
    *lock.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(cb));
}

#[cfg(target_os = "macos")]
fn emit_clean_key(ev: CleanModeKeyEvent) {
    if let Some(lock) = CLEAN_KEY_LISTENER.get() {
        if let Ok(guard) = lock.try_lock() {
            if let Some(cb) = guard.as_ref() {
                cb(ev);
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod cg_ffi {
    use std::ffi::c_void;

    pub type CGEventTapProxy = *mut c_void;
    pub type CGEventRef = *mut c_void;
    pub type CGEventSourceRef = *mut c_void;
    pub type CFMachPortRef = *mut c_void;
    pub type CFRunLoopSourceRef = *mut c_void;
    pub type CFRunLoopRef = *mut c_void;
    pub type CFStringRef = *const c_void;

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct CGPoint {
        pub x: f64,
        pub y: f64,
    }

    pub type CGEventTapCallBack = extern "C" fn(
        proxy: CGEventTapProxy,
        event_type: u32,
        event: CGEventRef,
        user_info: *mut c_void,
    ) -> CGEventRef;

    pub const K_CG_SESSION_EVENT_TAP: u32 = 1;
    pub const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
    pub const K_CG_EVENT_TAP_OPTION_DEFAULT: u32 = 0; // Active tap (allows modifying mouse scroll)
    pub const K_CG_EVENT_LEFT_MOUSE_DOWN: u32 = 1;
    pub const K_CG_EVENT_RIGHT_MOUSE_DOWN: u32 = 3;
    pub const K_CG_EVENT_KEY_DOWN: u32 = 10;
    pub const K_CG_EVENT_KEY_UP: u32 = 11;
    pub const K_CG_EVENT_FLAGS_CHANGED: u32 = 12;
    pub const K_CG_EVENT_SCROLL_WHEEL: u32 = 22;
    pub const K_CG_EVENT_OTHER_MOUSE_DOWN: u32 = 25;
    pub const K_CG_EVENT_OTHER_MOUSE_UP: u32 = 26;
    pub const K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
    pub const K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;
    pub const K_CG_KEYBOARD_EVENT_AUTOREPEAT: u32 = 8;
    pub const K_CG_KEYBOARD_EVENT_KEYCODE: u32 = 9;
    pub const K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS1: u32 = 11;
    pub const K_CG_SCROLL_WHEEL_EVENT_IS_CONTINUOUS: u32 = 88;
    pub const K_CG_SCROLL_WHEEL_EVENT_POINT_DELTA_AXIS1: u32 = 96;
    pub const K_CG_HID_EVENT_TAP: u32 = 0;
    pub const K_CG_MOUSE_BUTTON_CENTER: u32 = 2;
    pub const K_CG_EVENT_FLAG_MASK_ALPHA_SHIFT: u64 = 0x0001_0000;
    pub const K_CG_EVENT_FLAG_MASK_SHIFT: u64 = 0x0002_0000;
    pub const K_CG_EVENT_FLAG_MASK_CONTROL: u64 = 0x0004_0000;
    pub const K_CG_EVENT_FLAG_MASK_ALTERNATE: u64 = 0x0008_0000;
    pub const K_CG_EVENT_FLAG_MASK_COMMAND: u64 = 0x0010_0000;
    pub const K_CG_EVENT_FLAG_MASK_SECONDARY_FN: u64 = 0x0080_0000;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        pub fn CGEventTapCreate(
            tap: u32,
            place: u32,
            options: u32,
            events_of_interest: u64,
            callback: CGEventTapCallBack,
            user_info: *mut c_void,
        ) -> CFMachPortRef;
        pub fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
        pub fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
        pub fn CGEventSetIntegerValueField(event: CGEventRef, field: u32, value: i64);
        pub fn CGEventGetFlags(event: CGEventRef) -> u64;
        pub fn CGEventSetFlags(event: CGEventRef, flags: u64);
        pub fn CGEventCreate(source: CGEventSourceRef) -> CGEventRef;
        pub fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
        pub fn CGEventCreateMouseEvent(
            source: CGEventSourceRef,
            mouse_type: u32,
            mouse_cursor_position: CGPoint,
            mouse_button: u32,
        ) -> CGEventRef;
        pub fn CGEventCreateKeyboardEvent(
            source: CGEventSourceRef,
            virtual_key: u16,
            key_down: bool,
        ) -> CGEventRef;
        pub fn CGEventPost(tap: u32, event: CGEventRef);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        pub static kCFRunLoopCommonModes: CFStringRef;
        pub fn CFMachPortCreateRunLoopSource(
            allocator: *const c_void,
            port: CFMachPortRef,
            order: isize,
        ) -> CFRunLoopSourceRef;
        pub fn CFRunLoopGetCurrent() -> CFRunLoopRef;
        pub fn CFRunLoopAddSource(
            rl: CFRunLoopRef,
            source: CFRunLoopSourceRef,
            mode: CFStringRef,
        );
        pub fn CFRunLoopRun();
        pub fn CFRelease(cf: *const c_void);
    }
}

/// Returns current global macOS mouse cursor location in top-left logical screen coordinates (`x`, `y`).
pub fn get_mouse_location() -> (f64, f64) {
    #[cfg(target_os = "macos")]
    unsafe {
        let ev = cg_ffi::CGEventCreate(std::ptr::null_mut());
        if ev.is_null() {
            return (0.0, 0.0);
        }
        let pt = cg_ffi::CGEventGetLocation(ev);
        cg_ffi::CFRelease(ev as *const c_void);
        (pt.x, pt.y)
    }
    #[cfg(not(target_os = "macos"))]
    {
        (0.0, 0.0)
    }
}

/// Posts a real native macOS middle mouse click at the current cursor coordinates.
pub fn post_middle_click() {
    #[cfg(target_os = "macos")]
    unsafe {
        let (x, y) = get_mouse_location();
        let pt = cg_ffi::CGPoint { x, y };
        let down = cg_ffi::CGEventCreateMouseEvent(
            std::ptr::null_mut(),
            cg_ffi::K_CG_EVENT_OTHER_MOUSE_DOWN,
            pt,
            cg_ffi::K_CG_MOUSE_BUTTON_CENTER,
        );
        let up = cg_ffi::CGEventCreateMouseEvent(
            std::ptr::null_mut(),
            cg_ffi::K_CG_EVENT_OTHER_MOUSE_UP,
            pt,
            cg_ffi::K_CG_MOUSE_BUTTON_CENTER,
        );
        if !down.is_null() {
            cg_ffi::CGEventPost(cg_ffi::K_CG_HID_EVENT_TAP, down);
            cg_ffi::CFRelease(down as *const c_void);
        }
        if !up.is_null() {
            cg_ffi::CGEventPost(cg_ffi::K_CG_HID_EVENT_TAP, up);
            cg_ffi::CFRelease(up as *const c_void);
        }
    }
}

/// Deletes `backspaces` characters and triggers `⌘V` to expand a text snippet in the active app.
pub fn replace_typed_keyword_with_paste(backspaces: usize) {
    #[cfg(target_os = "macos")]
    unsafe {
        for _ in 0..backspaces {
            let down = cg_ffi::CGEventCreateKeyboardEvent(std::ptr::null_mut(), 51, true); // Delete
            let up = cg_ffi::CGEventCreateKeyboardEvent(std::ptr::null_mut(), 51, false);
            if !down.is_null() {
                cg_ffi::CGEventPost(cg_ffi::K_CG_HID_EVENT_TAP, down);
                cg_ffi::CFRelease(down as *const c_void);
            }
            if !up.is_null() {
                cg_ffi::CGEventPost(cg_ffi::K_CG_HID_EVENT_TAP, up);
                cg_ffi::CFRelease(up as *const c_void);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(12));
        // Cmd+V (keycode 9 = 'v')
        let v_down = cg_ffi::CGEventCreateKeyboardEvent(std::ptr::null_mut(), 9, true);
        let v_up = cg_ffi::CGEventCreateKeyboardEvent(std::ptr::null_mut(), 9, false);
        if !v_down.is_null() {
            cg_ffi::CGEventSetFlags(v_down, cg_ffi::K_CG_EVENT_FLAG_MASK_COMMAND);
            cg_ffi::CGEventPost(cg_ffi::K_CG_HID_EVENT_TAP, v_down);
            cg_ffi::CFRelease(v_down as *const c_void);
        }
        if !v_up.is_null() {
            cg_ffi::CGEventSetFlags(v_up, cg_ffi::K_CG_EVENT_FLAG_MASK_COMMAND);
            cg_ffi::CGEventPost(cg_ffi::K_CG_HID_EVENT_TAP, v_up);
            cg_ffi::CFRelease(v_up as *const c_void);
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = backspaces;
    }
}

/// Converts macOS US ANSI keycode + shift flag to printable ASCII for text snippet keyword matching.
pub fn keycode_to_char(keycode: i64, shift: bool) -> Option<char> {
    let pair = match keycode {
        0 => ('a', 'A'),
        1 => ('s', 'S'),
        2 => ('d', 'D'),
        3 => ('f', 'F'),
        4 => ('h', 'H'),
        5 => ('g', 'G'),
        6 => ('z', 'Z'),
        7 => ('x', 'X'),
        8 => ('c', 'C'),
        9 => ('v', 'V'),
        11 => ('b', 'B'),
        12 => ('q', 'Q'),
        13 => ('w', 'W'),
        14 => ('e', 'E'),
        15 => ('r', 'R'),
        16 => ('y', 'Y'),
        17 => ('t', 'T'),
        18 => ('1', '!'),
        19 => ('2', '@'),
        20 => ('3', '#'),
        21 => ('4', '$'),
        22 => ('6', '^'),
        23 => ('5', '%'),
        24 => ('=', '+'),
        25 => ('9', '('),
        26 => ('7', '&'),
        27 => ('-', '_'),
        28 => ('8', '*'),
        29 => ('0', ')'),
        31 => ('o', 'O'),
        32 => ('u', 'U'),
        34 => ('i', 'I'),
        35 => ('p', 'P'),
        37 => ('l', 'L'),
        38 => ('j', 'J'),
        40 => ('k', 'K'),
        41 => (';', ':'),
        43 => (',', '<'),
        44 => ('/', '?'),
        45 => ('n', 'N'),
        46 => ('m', 'M'),
        47 => ('.', '>'),
        49 => (' ', ' '),
        _ => return None,
    };
    Some(if shift { pair.1 } else { pair.0 })
}

#[derive(Clone)]
pub struct EventTapFlags {
    pub keyboard_sounds: Arc<AtomicBool>,
    pub mouse_click_sounds: Arc<AtomicBool>,
    pub text_snippets: Arc<AtomicBool>,
    pub smooth_mouse_scroll: Arc<AtomicBool>,
    pub reverse_mouse_scroll: Arc<AtomicBool>,
    pub clean_mode_lock: Arc<AtomicBool>,
}

struct TapContext {
    flags: EventTapFlags,
    on_key: Box<dyn Fn(i64, Option<char>, bool, bool) + Send + Sync>,
    #[cfg(target_os = "macos")]
    tap_port: std::sync::atomic::AtomicPtr<c_void>,
    #[cfg(target_os = "macos")]
    esc_state: Mutex<(Option<Instant>, Vec<Instant>)>,
}

#[cfg(target_os = "macos")]
fn modifier_flag_is_down(keycode: i64, flags: u64) -> bool {
    match keycode {
        56 | 60 => (flags & cg_ffi::K_CG_EVENT_FLAG_MASK_SHIFT) != 0,
        59 | 62 => (flags & cg_ffi::K_CG_EVENT_FLAG_MASK_CONTROL) != 0,
        58 | 61 => (flags & cg_ffi::K_CG_EVENT_FLAG_MASK_ALTERNATE) != 0,
        55 | 54 => (flags & cg_ffi::K_CG_EVENT_FLAG_MASK_COMMAND) != 0,
        57 => (flags & cg_ffi::K_CG_EVENT_FLAG_MASK_ALPHA_SHIFT) != 0,
        63 => (flags & cg_ffi::K_CG_EVENT_FLAG_MASK_SECONDARY_FN) != 0,
        _ => true,
    }
}

#[cfg(target_os = "macos")]
extern "C" fn event_tap_callback(
    _proxy: cg_ffi::CGEventTapProxy,
    event_type: u32,
    event: cg_ffi::CGEventRef,
    user_info: *mut c_void,
) -> cg_ffi::CGEventRef {
    if user_info.is_null() {
        return event;
    }
    let ctx = unsafe { &*(user_info as *const TapContext) };
    if event_type == cg_ffi::K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT
        || event_type == cg_ffi::K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT
    {
        let port = ctx.tap_port.load(Ordering::Relaxed);
        if !port.is_null() {
            unsafe { cg_ffi::CGEventTapEnable(port, true) };
        }
        return event;
    }

    // --- Keyboard & Trackpad Clean Mode OS-level input lock ---
    // Swallows all keystrokes, modifiers, scrolling, and right/middle clicks while
    // forwarding every hardware keycode to the Clean Mode UI. Holding Esc for 1.5s
    // natively unlocks as a zero-trap failsafe.
    if ctx.flags.clean_mode_lock.load(Ordering::Relaxed) {
        if event_type == cg_ffi::K_CG_EVENT_KEY_DOWN || event_type == cg_ffi::K_CG_EVENT_KEY_UP {
            let is_up = event_type == cg_ffi::K_CG_EVENT_KEY_UP;
            let keycode = unsafe {
                cg_ffi::CGEventGetIntegerValueField(event, cg_ffi::K_CG_KEYBOARD_EVENT_KEYCODE)
            };
            let is_repeat = unsafe {
                cg_ffi::CGEventGetIntegerValueField(event, cg_ffi::K_CG_KEYBOARD_EVENT_AUTOREPEAT)
            } != 0;

            let mut unlock_triggered = false;
            if keycode == 53 {
                if let Ok(mut esc_guard) = ctx.esc_state.try_lock() {
                    let (down_since, taps) = &mut *esc_guard;
                    let now = Instant::now();
                    if is_up {
                        if let Some(started) = down_since.take() {
                            if started.elapsed().as_millis() >= 950 {
                                unlock_triggered = true;
                            }
                        }
                    } else if !is_repeat {
                        *down_since = Some(now);
                        // Triple-tap Esc within 1.2s ALWAYS unlocks as a zero-trap escape hatch
                        taps.retain(|t| now.duration_since(*t).as_millis() <= 1200);
                        taps.push(now);
                        if taps.len() >= 3 {
                            taps.clear();
                            *down_since = None;
                            unlock_triggered = true;
                        }
                    } else if let Some(started) = *down_since {
                        if started.elapsed().as_millis() >= 950 {
                            *down_since = None;
                            taps.clear();
                            unlock_triggered = true;
                        }
                    }
                }
            }

            if unlock_triggered {
                ctx.flags.clean_mode_lock.store(false, Ordering::Relaxed);
            }

            if !is_repeat || unlock_triggered {
                emit_clean_key(CleanModeKeyEvent {
                    keycode,
                    is_up,
                    unlock_triggered,
                });
            }
            return std::ptr::null_mut();
        } else if event_type == cg_ffi::K_CG_EVENT_FLAGS_CHANGED {
            let keycode = unsafe {
                cg_ffi::CGEventGetIntegerValueField(event, cg_ffi::K_CG_KEYBOARD_EVENT_KEYCODE)
            };
            let flags = unsafe { cg_ffi::CGEventGetFlags(event) };
            let is_down = modifier_flag_is_down(keycode, flags);
            emit_clean_key(CleanModeKeyEvent {
                keycode,
                is_up: !is_down,
                unlock_triggered: false,
            });
            return std::ptr::null_mut();
        } else if event_type == cg_ffi::K_CG_EVENT_SCROLL_WHEEL
            || event_type == cg_ffi::K_CG_EVENT_RIGHT_MOUSE_DOWN
            || event_type == cg_ffi::K_CG_EVENT_OTHER_MOUSE_DOWN
            || event_type == cg_ffi::K_CG_EVENT_OTHER_MOUSE_UP
        {
            return std::ptr::null_mut();
        }
    } else if let Ok(mut esc_guard) = ctx.esc_state.try_lock() {
        if esc_guard.0.is_some() || !esc_guard.1.is_empty() {
            esc_guard.0 = None;
            esc_guard.1.clear();
        }
    }

    if event_type == cg_ffi::K_CG_EVENT_KEY_DOWN || event_type == cg_ffi::K_CG_EVENT_KEY_UP {
        let kb = ctx.flags.keyboard_sounds.load(Ordering::Relaxed);
        let snip = ctx.flags.text_snippets.load(Ordering::Relaxed);
        if kb || snip {
            let is_up = event_type == cg_ffi::K_CG_EVENT_KEY_UP;
            let is_repeat = unsafe {
                cg_ffi::CGEventGetIntegerValueField(event, cg_ffi::K_CG_KEYBOARD_EVENT_AUTOREPEAT)
            } != 0;
            let keycode = unsafe {
                cg_ffi::CGEventGetIntegerValueField(event, cg_ffi::K_CG_KEYBOARD_EVENT_KEYCODE)
            };
            let ch = if is_up {
                None
            } else {
                let flags = unsafe { cg_ffi::CGEventGetFlags(event) };
                let has_meta = (flags
                    & (cg_ffi::K_CG_EVENT_FLAG_MASK_COMMAND
                        | cg_ffi::K_CG_EVENT_FLAG_MASK_CONTROL
                        | cg_ffi::K_CG_EVENT_FLAG_MASK_ALTERNATE))
                    != 0;
                if has_meta {
                    None
                } else {
                    keycode_to_char(keycode, (flags & cg_ffi::K_CG_EVENT_FLAG_MASK_SHIFT) != 0)
                }
            };
            (ctx.on_key)(keycode, ch, is_up, is_repeat);
        }
    } else if event_type == cg_ffi::K_CG_EVENT_LEFT_MOUSE_DOWN
        || event_type == cg_ffi::K_CG_EVENT_RIGHT_MOUSE_DOWN
    {
        if ctx.flags.keyboard_sounds.load(Ordering::Relaxed)
            && ctx.flags.mouse_click_sounds.load(Ordering::Relaxed)
        {
            // Sentinel keycode -1 signals a mouse click sound
            (ctx.on_key)(-1, None, false, false);
        }
    } else if event_type == cg_ffi::K_CG_EVENT_SCROLL_WHEEL {
        // Only touch stepped (non-continuous) external mouse scroll wheels; keep Apple Trackpad native!
        let is_continuous = unsafe {
            cg_ffi::CGEventGetIntegerValueField(event, cg_ffi::K_CG_SCROLL_WHEEL_EVENT_IS_CONTINUOUS)
        };
        if is_continuous == 0 {
            let reverse = ctx.flags.reverse_mouse_scroll.load(Ordering::Relaxed);
            let smooth = ctx.flags.smooth_mouse_scroll.load(Ordering::Relaxed);
            if reverse || smooth {
                let delta = unsafe {
                    cg_ffi::CGEventGetIntegerValueField(
                        event,
                        cg_ffi::K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS1,
                    )
                };
                if delta != 0 {
                    let sign = if reverse { -1 } else { 1 };
                    let scaled = if smooth {
                        delta * sign * 14
                    } else {
                        delta * sign
                    };
                    unsafe {
                        if smooth {
                            cg_ffi::CGEventSetIntegerValueField(
                                event,
                                cg_ffi::K_CG_SCROLL_WHEEL_EVENT_POINT_DELTA_AXIS1,
                                scaled,
                            );
                        } else {
                            cg_ffi::CGEventSetIntegerValueField(
                                event,
                                cg_ffi::K_CG_SCROLL_WHEEL_EVENT_DELTA_AXIS1,
                                scaled,
                            );
                        }
                    }
                }
            }
        }
    }

    event
}

/// Spawns a unified macOS `CGEventTap` powering Global Keyboard Sounds (down + up),
/// Text Snippet Auto-Expansion, and External Mouse Smooth/Reverse Scrolling.
/// If Accessibility permission is not yet granted at launch, retries quietly every 4s
/// and sets `active_flag` to `true` the moment the user enables Accessibility (no restart needed).
pub fn spawn_global_event_tap<F>(
    flags: EventTapFlags,
    active_flag: Arc<AtomicBool>,
    on_key: F,
) -> bool
where
    F: Fn(i64, Option<char>, bool, bool) + Send + Sync + 'static,
{
    #[cfg(target_os = "macos")]
    {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        std::thread::spawn(move || {
            let ctx = Box::new(TapContext {
                flags,
                on_key: Box::new(on_key),
                tap_port: std::sync::atomic::AtomicPtr::new(std::ptr::null_mut()),
                esc_state: Mutex::new((None, Vec::new())),
            });
            let ctx_ptr = Box::into_raw(ctx);
            let mask: u64 = (1u64 << cg_ffi::K_CG_EVENT_LEFT_MOUSE_DOWN)
                | (1u64 << cg_ffi::K_CG_EVENT_RIGHT_MOUSE_DOWN)
                | (1u64 << cg_ffi::K_CG_EVENT_KEY_DOWN)
                | (1u64 << cg_ffi::K_CG_EVENT_KEY_UP)
                | (1u64 << cg_ffi::K_CG_EVENT_FLAGS_CHANGED)
                | (1u64 << cg_ffi::K_CG_EVENT_SCROLL_WHEEL)
                | (1u64 << cg_ffi::K_CG_EVENT_OTHER_MOUSE_DOWN)
                | (1u64 << cg_ffi::K_CG_EVENT_OTHER_MOUSE_UP);

            let mut notified_initial = false;
            loop {
                let tap = unsafe {
                    cg_ffi::CGEventTapCreate(
                        cg_ffi::K_CG_SESSION_EVENT_TAP,
                        cg_ffi::K_CG_HEAD_INSERT_EVENT_TAP,
                        cg_ffi::K_CG_EVENT_TAP_OPTION_DEFAULT,
                        mask,
                        event_tap_callback,
                        ctx_ptr as *mut c_void,
                    )
                };
                if !tap.is_null() {
                    unsafe {
                        (*ctx_ptr).tap_port.store(tap, Ordering::Relaxed);
                        let source = cg_ffi::CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
                        let rl = cg_ffi::CFRunLoopGetCurrent();
                        cg_ffi::CFRunLoopAddSource(rl, source, cg_ffi::kCFRunLoopCommonModes);
                        cg_ffi::CGEventTapEnable(tap, true);
                        active_flag.store(true, Ordering::Relaxed);
                        if !notified_initial {
                            let _ = tx.send(true);
                            notified_initial = true;
                        }
                        cg_ffi::CFRunLoopRun();
                    }
                    active_flag.store(false, Ordering::Relaxed);
                } else if !notified_initial {
                    let _ = tx.send(false);
                    notified_initial = true;
                }
                std::thread::sleep(std::time::Duration::from_secs(4));
            }
        });
        rx.recv_timeout(std::time::Duration::from_millis(800))
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (flags, active_flag, on_key);
        false
    }
}
