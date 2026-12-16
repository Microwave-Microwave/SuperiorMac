use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const COMPACT_W: f64 = 320.0;
const COMPACT_H: f64 = 38.0;
const EXPANDED_W: f64 = 540.0;
const EXPANDED_H: f64 = 220.0;

#[cfg(target_os = "macos")]
fn configure_macos_notch_window(window: &WebviewWindow) {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    if let Ok(ns_win_ptr) = window.ns_window() {
        let ns_win = unsafe { &*(ns_win_ptr as *const NSWindow) };
        // Level 27 sits cleanly above NSMainMenuWindowLevel (24) right over the physical MacBook notch
        ns_win.setLevel(27);
        ns_win.setHasShadow(false);
        ns_win.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
    }
}

fn position_top_center(window: &WebviewWindow, width: f64, height: f64) {
    let _ = window.set_size(LogicalSize::new(width, height));
    if let Ok(Some(monitor)) = window.primary_monitor() {
        let scale = monitor.scale_factor();
        let screen_w = monitor.size().width as f64 / scale;
        let x = ((screen_w - width) / 2.0).max(0.0);
        let _ = window.set_position(LogicalPosition::new(x, 0.0));
    }
}

/// Ensures the floating macOS Notch Hub overlay window exists and is anchored to the top-center notch.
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
        configure_macos_notch_window(&w);

        position_top_center(&w, COMPACT_W, COMPACT_H);
        w
    };

    if show {
        position_top_center(&window, COMPACT_W, COMPACT_H);
        let _ = window.show();
    } else {
        let _ = window.hide();
    }
    Ok(())
}

/// Smoothly switches the floating Notch Hub overlay between compact (hugging the notch) and expanded.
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
