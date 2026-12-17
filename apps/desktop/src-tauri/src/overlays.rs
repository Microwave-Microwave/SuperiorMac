use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

// Fixed transparent overlay canvas for Notch Hub — NEVER resized during hover/expand (zero jank!)
const NOTCH_CANVAS_W: f64 = 600.0;
const NOTCH_CANVAS_H: f64 = 270.0;

static NOTCH_VISIBLE: AtomicBool = AtomicBool::new(false);
static SPOTLIGHT_VISIBLE: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "macos")]
fn set_macos_overlay_props(window: &WebviewWindow, level: isize, ignores_mouse: bool, shadow: bool) {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    if let Ok(ns_win_ptr) = window.ns_window() {
        let ns_win = unsafe { &*(ns_win_ptr as *const NSWindow) };
        ns_win.setLevel(level);
        ns_win.setHasShadow(shadow);
        ns_win.setIgnoresMouseEvents(ignores_mouse);
        // Critical: NEVER disappear when user Cmd-Tabs / Alt-Tabs or activates another app!
        ns_win.setHidesOnDeactivate(false);
        ns_win.setCanHide(false);
        ns_win.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
    }
}

#[cfg(target_os = "macos")]
fn set_ignores_mouse_macos(window: &WebviewWindow, ignores: bool) {
    use objc2_app_kit::NSWindow;
    if let Ok(ns_win_ptr) = window.ns_window() {
        let ns_win = unsafe { &*(ns_win_ptr as *const NSWindow) };
        ns_win.setIgnoresMouseEvents(ignores);
    }
}

#[cfg(target_os = "macos")]
fn order_front_macos(window: &WebviewWindow) {
    use objc2_app_kit::NSWindow;
    if let Ok(ns_win_ptr) = window.ns_window() {
        let ns_win = unsafe { &*(ns_win_ptr as *const NSWindow) };
        ns_win.orderFrontRegardless();
    }
}

fn screen_logical_size(window: &WebviewWindow) -> (f64, f64) {
    if let Ok(Some(monitor)) = window.primary_monitor() {
        let scale = monitor.scale_factor();
        return (
            monitor.size().width as f64 / scale,
            monitor.size().height as f64 / scale,
        );
    }
    (1470.0, 956.0)
}

fn position_top_center(window: &WebviewWindow, width: f64, height: f64) {
    let _ = window.set_size(LogicalSize::new(width, height));
    let (sw, _) = screen_logical_size(window);
    let x = ((sw - width) / 2.0).max(0.0);
    let _ = window.set_position(LogicalPosition::new(x, 0.0));
}

// --- 1. Liquid-Smooth Zero-Resize Floating Notch Hub ---

pub fn ensure_notch_window(app: &AppHandle, show: bool) -> Result<(), String> {
    let window = if let Some(existing) = app.get_webview_window("notch") {
        existing
    } else {
        let w = WebviewWindowBuilder::new(
            app,
            "notch",
            WebviewUrl::App("index.html?view=notch".into()),
        )
        .title("SuperiorMac Notch Hub")
        .inner_size(NOTCH_CANVAS_W, NOTCH_CANVAS_H)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;

        // Start click-through so transparent area below collapsed notch NEVER blocks clicks
        #[cfg(target_os = "macos")]
        set_macos_overlay_props(&w, 27, true, false);
        position_top_center(&w, NOTCH_CANVAS_W, NOTCH_CANVAS_H);
        w
    };

    NOTCH_VISIBLE.store(show, Ordering::Relaxed);
    if show {
        #[cfg(target_os = "macos")]
        set_macos_overlay_props(&window, 27, true, false);
        position_top_center(&window, NOTCH_CANVAS_W, NOTCH_CANVAS_H);
        let _ = window.show();
        #[cfg(target_os = "macos")]
        order_front_macos(&window);
    } else {
        let _ = window.hide();
    }
    Ok(())
}

/// Starts the 60Hz native macOS cursor tracker for:
/// (a) butter-smooth zero-resize Notch Hub hover expansion + click-through pass-through,
/// (b) live click-through Cursor Spotlight tracking.
pub fn start_overlay_cursor_loop(app: AppHandle) {
    std::thread::spawn(move || {
        let mut expanded = false;
        let mut left_since: Option<Instant> = None;
        let mut collapse_clickthrough_at: Option<Instant> = None;
        let mut last_spot_pos: (i32, i32) = (-1, -1);

        loop {
            let notch_on = NOTCH_VISIBLE.load(Ordering::Relaxed);
            let spot_on = SPOTLIGHT_VISIBLE.load(Ordering::Relaxed);

            if !notch_on && !spot_on {
                std::thread::sleep(Duration::from_millis(120));
                continue;
            }

            let (mx, my) = sm_macos::events::get_mouse_location();

            // A. Smooth Notch Hub hit-testing with zero window resize (AppKit calls dispatched to main thread)
            if notch_on {
                if let Some(w) = app.get_webview_window("notch") {
                    let (sw, _) = screen_logical_size(&w);
                    let cx = sw / 2.0;

                    if !expanded {
                        // Compact notch hit zone: center ±172px, top 38px
                        let in_notch = (mx - cx).abs() <= 172.0 && my <= 38.0;
                        if in_notch {
                            expanded = true;
                            left_since = None;
                            collapse_clickthrough_at = None;
                            let app_mt = app.clone();
                            let _ = app.run_on_main_thread(move || {
                                if let Some(win) = app_mt.get_webview_window("notch") {
                                    #[cfg(target_os = "macos")]
                                    {
                                        set_ignores_mouse_macos(&win, false);
                                        order_front_macos(&win);
                                    }
                                    let _ = win.emit("notch:expanded", true);
                                }
                            });
                        } else if let Some(t) = collapse_clickthrough_at {
                            if t.elapsed() >= Duration::from_millis(260) {
                                collapse_clickthrough_at = None;
                                let app_mt = app.clone();
                                let _ = app.run_on_main_thread(move || {
                                    if let Some(win) = app_mt.get_webview_window("notch") {
                                        #[cfg(target_os = "macos")]
                                        set_ignores_mouse_macos(&win, true);
                                    }
                                });
                            }
                        }
                    } else {
                        // Expanded card hit zone with generous grace margin
                        let in_expanded = (mx - cx).abs() <= 294.0 && my <= 252.0;
                        if in_expanded {
                            left_since = None;
                        } else {
                            let started = left_since.get_or_insert_with(Instant::now);
                            if started.elapsed() >= Duration::from_millis(300) {
                                expanded = false;
                                left_since = None;
                                collapse_clickthrough_at = Some(Instant::now());
                                let _ = w.emit("notch:expanded", false);
                            }
                        }
                    }
                }
            }

            // B. Live Cursor Spotlight tracking
            if spot_on {
                let ix = mx.round() as i32;
                let iy = my.round() as i32;
                if (ix - last_spot_pos.0).abs() >= 1 || (iy - last_spot_pos.1).abs() >= 1 {
                    last_spot_pos = (ix, iy);
                    if let Some(w) = app.get_webview_window("cursor_spotlight") {
                        let _ = w.emit("spotlight:pos", (ix, iy));
                    }
                }
            }

            std::thread::sleep(Duration::from_millis(16)); // 60Hz smooth response
        }
    });
}

pub fn set_notch_expanded(app: &AppHandle, expanded: bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("notch") {
        #[cfg(target_os = "macos")]
        set_ignores_mouse_macos(&window, !expanded);
        let _ = window.emit("notch:expanded", expanded);
    }
    Ok(())
}

pub fn set_notch_visible(app: &AppHandle, visible: bool) -> Result<bool, String> {
    ensure_notch_window(app, visible)?;
    Ok(visible)
}

pub fn is_notch_visible(_app: &AppHandle) -> bool {
    NOTCH_VISIBLE.load(Ordering::Relaxed)
}

// --- 2. Global Floating Command Bar (summoned over ANY app via Option+Space) ---

pub fn toggle_command_bar(app: &AppHandle) -> Result<bool, String> {
    let window = if let Some(existing) = app.get_webview_window("command_bar") {
        existing
    } else {
        let w = WebviewWindowBuilder::new(
            app,
            "command_bar",
            WebviewUrl::App("index.html?view=command_bar".into()),
        )
        .title("SuperiorMac Command Bar")
        .inner_size(620.0, 440.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;

        #[cfg(target_os = "macos")]
        set_macos_overlay_props(&w, 30, false, false);

        let (sw, sh) = screen_logical_size(&w);
        let _ = w.set_position(LogicalPosition::new(
            ((sw - 620.0) / 2.0).max(0.0),
            (sh * 0.16).max(60.0),
        ));
        w
    };

    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        Ok(false)
    } else {
        let _ = window.show();
        let _ = window.set_focus();
        #[cfg(target_os = "macos")]
        order_front_macos(&window);
        let _ = window.emit("command_bar:focus", ());
        Ok(true)
    }
}

pub fn hide_command_bar(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("command_bar") {
        let _ = w.hide();
    }
}

// --- 3. Floating Widget Dock ---

pub fn set_widget_dock_visible(app: &AppHandle, visible: bool) -> Result<bool, String> {
    let window = if let Some(existing) = app.get_webview_window("widget_dock") {
        existing
    } else {
        let w = WebviewWindowBuilder::new(
            app,
            "widget_dock",
            WebviewUrl::App("index.html?view=widget_dock".into()),
        )
        .title("SuperiorMac Widget Dock")
        .inner_size(580.0, 78.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;

        #[cfg(target_os = "macos")]
        set_macos_overlay_props(&w, 20, false, false);

        let (sw, sh) = screen_logical_size(&w);
        let _ = w.set_position(LogicalPosition::new(
            ((sw - 580.0) / 2.0).max(0.0),
            (sh - 168.0).max(40.0),
        ));
        w
    };

    if visible {
        let _ = window.show();
        #[cfg(target_os = "macos")]
        order_front_macos(&window);
    } else {
        let _ = window.hide();
    }
    Ok(visible)
}

// --- 4. Floating File Shelf ---

pub fn set_file_shelf_visible(app: &AppHandle, visible: bool) -> Result<bool, String> {
    let window = if let Some(existing) = app.get_webview_window("file_shelf") {
        existing
    } else {
        let w = WebviewWindowBuilder::new(
            app,
            "file_shelf",
            WebviewUrl::App("index.html?view=file_shelf".into()),
        )
        .title("SuperiorMac File Shelf")
        .inner_size(276.0, 340.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;

        #[cfg(target_os = "macos")]
        set_macos_overlay_props(&w, 20, false, false);

        let (sw, sh) = screen_logical_size(&w);
        let _ = w.set_position(LogicalPosition::new(
            (sw - 294.0).max(0.0),
            ((sh - 340.0) / 2.0).max(40.0),
        ));
        w
    };

    if visible {
        let _ = window.show();
        #[cfg(target_os = "macos")]
        order_front_macos(&window);
    } else {
        let _ = window.hide();
    }
    Ok(visible)
}

// --- 5. Real Click-Through Display Dimming Shade Overlay ---

pub fn set_dimming_shade(app: &AppHandle, pct: u8) -> Result<u8, String> {
    let clamped = pct.min(80);
    if clamped == 0 {
        if let Some(w) = app.get_webview_window("dimming_shade") {
            let _ = w.hide();
        }
        return Ok(0);
    }

    let window = if let Some(existing) = app.get_webview_window("dimming_shade") {
        existing
    } else {
        let w = WebviewWindowBuilder::new(
            app,
            "dimming_shade",
            WebviewUrl::App(format!("index.html?view=dimming&pct={}", clamped).into()),
        )
        .title("SuperiorMac Dimming Shade")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;

        let (sw, sh) = screen_logical_size(&w);
        let _ = w.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = w.set_size(LogicalSize::new(sw, sh));
        #[cfg(target_os = "macos")]
        set_macos_overlay_props(&w, 1000, true, false);
        w
    };

    let _ = window.show();
    #[cfg(target_os = "macos")]
    order_front_macos(&window);
    let _ = window.emit("dimming:update", clamped);
    Ok(clamped)
}

// --- 6. Real Click-Through Cursor Spotlight Overlay ---

pub fn set_cursor_spotlight(app: &AppHandle, active: bool, radius: u16) -> Result<bool, String> {
    SPOTLIGHT_VISIBLE.store(active, Ordering::Relaxed);
    if !active {
        if let Some(w) = app.get_webview_window("cursor_spotlight") {
            let _ = w.hide();
        }
        return Ok(false);
    }

    let window = if let Some(existing) = app.get_webview_window("cursor_spotlight") {
        existing
    } else {
        let w = WebviewWindowBuilder::new(
            app,
            "cursor_spotlight",
            WebviewUrl::App(format!("index.html?view=cursor_spotlight&r={}", radius).into()),
        )
        .title("SuperiorMac Cursor Spotlight")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .resizable(false)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?;

        let (sw, sh) = screen_logical_size(&w);
        let _ = w.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = w.set_size(LogicalSize::new(sw, sh));
        #[cfg(target_os = "macos")]
        set_macos_overlay_props(&w, 999, true, false);
        w
    };

    let _ = window.show();
    #[cfg(target_os = "macos")]
    order_front_macos(&window);
    let _ = window.emit("spotlight:radius", radius);
    Ok(true)
}

// --- 7. Real Fullscreen Keyboard Clean Mode Overlay ---

#[cfg(target_os = "macos")]
fn apply_clean_mode_fullscreen_macos(window: &WebviewWindow) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSScreen, NSWindow, NSWindowCollectionBehavior};

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let Ok(ns_win_ptr) = window.ns_window() else {
        return;
    };
    let ns_win = unsafe { &*(ns_win_ptr as *const NSWindow) };

    // Always cover 100% of the active display edge-to-edge (including menu bar, notch & Dock).
    let screen = NSScreen::mainScreen(mtm).or_else(|| NSScreen::screens(mtm).firstObject());
    if let Some(scr) = screen {
        let frame = scr.frame();
        ns_win.setFrame_display(frame, true);
    }

    ns_win.setLevel(1001);
    ns_win.setHasShadow(false);
    ns_win.setIgnoresMouseEvents(false);
    ns_win.setHidesOnDeactivate(false);
    ns_win.setCanHide(false);
    ns_win.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );

    let ns_app = NSApplication::sharedApplication(mtm);
    #[allow(deprecated)]
    ns_app.activateIgnoringOtherApps(true);
    ns_win.makeKeyAndOrderFront(None);
}

pub fn set_clean_mode_overlay(app: &AppHandle, active: bool) -> Result<bool, String> {
    if !active {
        if let Some(w) = app.get_webview_window("clean_mode") {
            let _ = w.hide();
        }
        return Ok(false);
    }

    let (sw, sh) = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| {
            let s = m.scale_factor();
            (m.size().width as f64 / s, m.size().height as f64 / s)
        })
        .unwrap_or((1470.0, 956.0));

    let window = if let Some(existing) = app.get_webview_window("clean_mode") {
        existing
    } else {
        WebviewWindowBuilder::new(
            app,
            "clean_mode",
            WebviewUrl::App("index.html?view=clean_mode".into()),
        )
        .title("SuperiorMac Clean Mode")
        .inner_size(sw, sh)
        .position(0.0, 0.0)
        .decorations(false)
        .transparent(false)
        .always_on_top(true)
        .resizable(true)
        .skip_taskbar(true)
        .shadow(false)
        .focused(true)
        .visible(false)
        .build()
        .map_err(|e| e.to_string())?
    };

    let _ = window.set_size(LogicalSize::new(sw, sh));
    let _ = window.set_position(LogicalPosition::new(0.0, 0.0));
    let _ = window.show();
    let _ = window.set_focus();

    #[cfg(target_os = "macos")]
    {
        let win_clone = window.clone();
        let _ = app.run_on_main_thread(move || {
            apply_clean_mode_fullscreen_macos(&win_clone);
        });
    }

    let _ = app.emit_to("clean_mode", "clean_mode:session_start", true);
    Ok(true)
}
