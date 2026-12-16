use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[cfg(target_os = "macos")]
mod cg_ffi {
    use std::ffi::c_void;

    pub type CGEventTapProxy = *mut c_void;
    pub type CGEventRef = *mut c_void;
    pub type CFMachPortRef = *mut c_void;
    pub type CFRunLoopSourceRef = *mut c_void;
    pub type CFRunLoopRef = *mut c_void;
    pub type CFStringRef = *const c_void;

    pub type CGEventTapCallBack = extern "C" fn(
        proxy: CGEventTapProxy,
        event_type: u32,
        event: CGEventRef,
        user_info: *mut c_void,
    ) -> CGEventRef;

    pub const K_CG_SESSION_EVENT_TAP: u32 = 1;
    pub const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
    pub const K_CG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;
    pub const K_CG_EVENT_KEY_DOWN: u32 = 10;
    pub const K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
    pub const K_CG_KEYBOARD_EVENT_KEYCODE: u32 = 9;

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
    }
}

struct TapContext {
    enabled: Arc<AtomicBool>,
    on_keydown: Box<dyn Fn(i64) + Send + Sync>,
    #[cfg(target_os = "macos")]
    tap_port: std::sync::atomic::AtomicPtr<c_void>,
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
    if event_type == cg_ffi::K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT {
        let port = ctx.tap_port.load(Ordering::Relaxed);
        if !port.is_null() {
            unsafe { cg_ffi::CGEventTapEnable(port, true) };
        }
        return event;
    }
    if event_type == cg_ffi::K_CG_EVENT_KEY_DOWN && ctx.enabled.load(Ordering::Relaxed) {
        let keycode =
            unsafe { cg_ffi::CGEventGetIntegerValueField(event, cg_ffi::K_CG_KEYBOARD_EVENT_KEYCODE) };
        (ctx.on_keydown)(keycode);
    }
    event
}

/// Spawns a real listen-only macOS `CGEventTap` on a dedicated CFRunLoop thread.
/// Calls `on_keydown(keycode)` on every system keystroke whenever `enabled` is true.
/// Returns `true` if the tap was successfully created (requires Accessibility or Input Monitoring).
pub fn spawn_global_keydown_listener<F>(enabled: Arc<AtomicBool>, on_keydown: F) -> bool
where
    F: Fn(i64) + Send + Sync + 'static,
{
    #[cfg(target_os = "macos")]
    {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        std::thread::spawn(move || {
            let ctx = Box::new(TapContext {
                enabled,
                on_keydown: Box::new(on_keydown),
                tap_port: std::sync::atomic::AtomicPtr::new(std::ptr::null_mut()),
            });
            let ctx_ptr = Box::into_raw(ctx);
            let mask: u64 = 1u64 << cg_ffi::K_CG_EVENT_KEY_DOWN;
            let tap = unsafe {
                cg_ffi::CGEventTapCreate(
                    cg_ffi::K_CG_SESSION_EVENT_TAP,
                    cg_ffi::K_CG_HEAD_INSERT_EVENT_TAP,
                    cg_ffi::K_CG_EVENT_TAP_OPTION_LISTEN_ONLY,
                    mask,
                    event_tap_callback,
                    ctx_ptr as *mut c_void,
                )
            };
            if tap.is_null() {
                let _ = tx.send(false);
                unsafe { drop(Box::from_raw(ctx_ptr)) };
                return;
            }
            unsafe {
                (*ctx_ptr).tap_port.store(tap, Ordering::Relaxed);
                let source = cg_ffi::CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
                let rl = cg_ffi::CFRunLoopGetCurrent();
                cg_ffi::CFRunLoopAddSource(rl, source, cg_ffi::kCFRunLoopCommonModes);
                cg_ffi::CGEventTapEnable(tap, true);
                let _ = tx.send(true);
                cg_ffi::CFRunLoopRun();
            }
        });
        rx.recv_timeout(std::time::Duration::from_millis(800))
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (enabled, on_keydown);
        false
    }
}
