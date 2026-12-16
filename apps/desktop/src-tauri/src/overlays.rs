use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

const COMPACT_W: f64 = 320.0;
const COMPACT_H: f64 = 38.0;
const EXPANDED_W: f64 = 540.0;
const EXPANDED_H: f64 = 220.0;

#[cfg(target_os = "macos")]
fn set_macos_overlay_props(window: &WebviewWindow, level: isize, ignores_mouse: bool, shadow: bool) {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    if let Ok(ns_win_ptr) = window.ns_window() {
        let ns_win = unsafe { &*(ns_win_ptr as *const NSWindow) };
        ns_win.setLevel(level);
        ns_win.setHasShadow(shadow);
        ns_win.setIgnoresMouseEvents(ignores_mouse);
        ns_win.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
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
    (1440.0, 900.0)
}

fn position_top_center(window: &WebviewWindow, width: f64, height: f64) {
    let _ = window.set_size(LogicalSize::new(width, height));
    let (sw, _) = screen_logical_size(window);
    let x = ((sw - width) / 2.0).max(0.0);
    let _ = window.set_position(LogicalPosition::new(x, 0.0));
}

// --- 1. Floating Notch Hub (anchored at top-center over physical MacBook notch) ---

pub fn ensure_notch_window(app: &AppHandle, show: bool) -> Result<(), String> {
    let window = if let Some(existing) = app.get_webview_window("notch") {
        existing
    } else {
        let w = WebviewWindowBuilder::new(app, "notch", WebviewUrl::App("index.html?view=notch".into()))
            .title("SuperiorMac Notch Hub")
            .inner_size(COMPACT_W, COMPACT_H)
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
        set_macos_overlay_props(&w, 27, false, false);
        position_top_center(&w, COMPACT_W, COMPACT_H);
        w
    };

    if show {
        position_top_center(&window, COMPACT_W, COMPACT_H);
        let _ = window.show();
        #[cfg(target_os = "macos")]
        order_front_macos(&window);
    } else {
        let _ = window.hide();
    }
    Ok(())
}

pub fn set_notch_expanded(app: &AppHandle, expanded: bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("notch") {
        if expanded {
            position_top_center(&window, EXPANDED_W, EXPANDED_H);
        } else {
            position_top_center(&window, COMPACT_W, COMPACT_H);
        }
    }
    Ok(())
}

pub fn set_notch_visible(app: &AppHandle, visible: bool) -> Result<bool, String> {
    ensure_notch_window(app, visible)?;
    Ok(visible)
}

pub fn is_notch_visible(app: &AppHandle) -> bool {
    app.get_webview_window("notch")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false)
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
        let _ = window.emit("command_bar:focus", ());
        Ok(true)
    }
}

pub fn hide_command_bar(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("command_bar") {
        let _ = w.hide();
    }
}

// --- 3. Floating Widget Dock (bottom-center translucent widget bar above macOS Dock) ---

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
    } else {
        let _ = window.hide();
    }
    Ok(visible)
}

// --- 4. Floating File Shelf (right-edge always-on-top translucent drop tray) ---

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
        set_macos_overlay_props(&w, 1000, true, false); // click-through!
        w
    };

    let _ = window.show();
    let _ = window.emit("dimming:update", clamped);
    Ok(clamped)
}

// --- 6. Real Fullscreen Keyboard Clean Mode Overlay ---

pub fn set_clean_mode_overlay(app: &AppHandle, active: bool) -> Result<bool, String> {
    if !active {
        if let Some(w) = app.get_webview_window("clean_mode") {
            let _ = w.hide();
        }
        return Ok(false);
    }

    let window = if let Some(existing) = app.get_webview_window("clean_mode") {
        existing
    } else {
        let w = WebviewWindowBuilder::new(
            app,
            "clean_mode",
            WebviewUrl::App("index.html?view=clean_mode".into()),
        )
        .title("SuperiorMac Clean Mode")
        .decorations(false)
        .transparent(false)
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
        set_macos_overlay_props(&w, 1001, false, false);
        w
    };

    let _ = window.show();
    let _ = window.set_focus();
    Ok(true)
}
