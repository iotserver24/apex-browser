mod adblock;
mod browser;
mod commands;
mod extensions;
mod models;
mod storage;
mod telemetry;

use browser::{run_monitor_tick, BrowserState, MAIN_WINDOW_LABEL, SHELL_WEBVIEW_LABEL};
use std::time::Duration;
use tauri::webview::WebviewBuilder;
use tauri::window::WindowBuilder;
use tauri::{
    Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Position, Rect,
    Size, WebviewUrl, WindowEvent,
};

/// Keeps the trusted "shell" child WebView locked to the exact window inner size in physical pixels.
/// Removes any conflict with `auto_resize()` and avoids HiDPI scale-factor math overflow during
/// maximize/fullscreen transitions on Linux GTK/Wayland/X11.
pub fn fit_shell_to_window(app: &tauri::AppHandle) {
    let Some(window) = app.get_window(MAIN_WINDOW_LABEL) else {
        return;
    };
    let Some(shell) = app.get_webview(SHELL_WEBVIEW_LABEL) else {
        return;
    };
    let Ok(mut phys) = window.inner_size() else {
        return;
    };

    // Guard against transient oversized WM geometry during fullscreen/maximize animations.
    if let Ok(Some(monitor)) = window.current_monitor() {
        let m = monitor.size();
        let is_max = window.is_maximized().unwrap_or(false);
        let is_fs = window.is_fullscreen().unwrap_or(false);
        if is_max || is_fs {
            phys = PhysicalSize::new(phys.width.min(m.width), phys.height.min(m.height));
        }
    }

    let w = phys.width.max(1);
    let h = phys.height.max(1);
    let _ = shell.set_bounds(Rect {
        position: Position::Physical(PhysicalPosition::new(0, 0)),
        size: Size::Physical(PhysicalSize::new(w, h)),
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("apex-browser"));

            let browser_state = BrowserState::new(data_dir);
            app.manage(browser_state);

            // Bare Window container hosting the trusted "shell" WebView plus lazy native child tab WebViews.
            let initial_w = 1440.0;
            let initial_h = 900.0;
            let window = WindowBuilder::new(app, MAIN_WINDOW_LABEL)
                .title("Apex Browser")
                .inner_size(initial_w, initial_h)
                .min_inner_size(900.0, 560.0)
                .decorations(false)
                .center()
                .build()?;

            let shell_builder = WebviewBuilder::new(
                SHELL_WEBVIEW_LABEL,
                WebviewUrl::App("index.html".into()),
            );

            let actual_phys = window.inner_size().ok();
            let scale = window.scale_factor().unwrap_or(1.0).max(0.5);
            let (fit_w, fit_h) = actual_phys
                .map(|p| ((p.width as f64 / scale).max(1.0), (p.height as f64 / scale).max(1.0)))
                .unwrap_or((initial_w, initial_h));

            window.add_child(
                shell_builder,
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(fit_w, fit_h),
            )?;

            // Ensure GTK/WM initial map aligns pixel-perfectly.
            let app_fit = app.handle().clone();
            std::thread::spawn(move || {
                for delay in [120u64, 380, 900] {
                    std::thread::sleep(Duration::from_millis(delay));
                    fit_shell_to_window(&app_fit);
                }
            });

            let app_for_events = app.handle().clone();
            window.on_window_event(move |event| match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    fit_shell_to_window(&app_for_events);
                    let win = app_for_events.get_window(MAIN_WINDOW_LABEL);
                    let is_max = win.as_ref().and_then(|w| w.is_maximized().ok()).unwrap_or(false);
                    let is_fs = win.as_ref().and_then(|w| w.is_fullscreen().ok()).unwrap_or(false);
                    let _ = app_for_events.emit("window://maximized", is_max);
                    let _ = app_for_events.emit("window://fullscreen", is_fs);
                }
                WindowEvent::CloseRequested { .. } => {
                    if let Some(st) = app_for_events.try_state::<BrowserState>() {
                        st.force_save();
                    }
                }
                _ => {}
            });

            // Lightweight background telemetry + Auto-Sleep + RAM Limiter loop.
            let monitor_app = app.handle().clone();
            std::thread::Builder::new()
                .name("apex-monitor".to_string())
                .spawn(move || {
                    std::thread::sleep(Duration::from_millis(700));
                    loop {
                        let (snap, game_mode) = run_monitor_tick(&monitor_app);
                        let _ = monitor_app.emit("telemetry://update", snap);
                        let sleep_ms = if game_mode { 4000 } else { 1500 };
                        std::thread::sleep(Duration::from_millis(sleep_ms));
                    }
                })?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::new_tab,
            commands::activate_tab,
            commands::close_tab,
            commands::duplicate_tab,
            commands::close_other_tabs,
            commands::close_sleeping_tabs,
            commands::restore_closed_tab,
            commands::navigate_tab,
            commands::reload_tab,
            commands::history_back,
            commands::history_forward,
            commands::toggle_pin_tab,
            commands::toggle_mute_tab,
            commands::toggle_tab_force_dark,
            commands::sleep_tab,
            commands::wake_tab,
            commands::sleep_background_tabs,
            commands::set_split_view,
            commands::set_viewport_bounds,
            commands::set_viewport_suspended,
            commands::set_active_workspace,
            commands::create_workspace,
            commands::toggle_bookmark,
            commands::remove_bookmark,
            commands::delete_history_item,
            commands::clear_history,
            commands::update_settings,
            commands::update_gx_limits,
            commands::toggle_game_mode,
            commands::set_active_mod,
            commands::toggle_adblock_whitelist,
            commands::run_cleaner,
            commands::get_telemetry,
            commands::set_tab_zoom,
            commands::find_in_page,
            commands::toggle_devtools,
            commands::toggle_extension,
            commands::install_custom_extension,
            commands::install_extension_from_path,
            commands::remove_extension,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_close,
            commands::window_start_drag,
            commands::window_toggle_fullscreen,
            commands::window_set_fullscreen,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Apex Browser");
}
