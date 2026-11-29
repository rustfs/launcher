mod binaries;
mod commands;
mod config;
mod error;
mod macho;
mod network;
mod platform;
mod process;
mod rustfs_update;
mod state;
mod version;

use state::{add_app_log, set_app_handle, terminate_rustfs_process};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};

fn focus_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// A minimized window still reports itself as visible. Clicking the tray in
/// that state should restore it; hiding it is only for a window the user can
/// already see.
fn tray_click_should_show(visible: bool, minimized: bool) -> bool {
    !visible || minimized
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();
    log::info!("Starting RustFS Launcher");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_single_instance::init(
            |app, _arguments, _cwd| {
                focus_main_window(app);
            },
        ))
        .setup(|app| {
            set_app_handle(app.handle().clone());
            add_app_log("RustFS Launcher started".to_string());

            add_app_log(format!("Detected platform: {}", platform::current_label()));
            if let Err(error) = platform::Platform::detect() {
                add_app_log(format!("WARNING: {error}"));
            }

            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let show_i = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

            let mut tray = TrayIconBuilder::with_id("rustfs-tray");
            match app.default_window_icon() {
                Some(icon) => tray = tray.icon(icon.clone()),
                // A tray entry without an icon still works and is far better
                // than refusing to start the launcher.
                None => log::warn!("No default window icon; tray icon will use the system default"),
            }

            let _tray = tray
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        add_app_log("Quit requested from tray, terminating...".to_string());
                        terminate_rustfs_process();
                        app.exit(0);
                    }
                    "show" => focus_main_window(app),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let visible = window.is_visible().unwrap_or(false);
                            let minimized = window.is_minimized().unwrap_or(false);
                            if tray_click_should_show(visible, minimized) {
                                focus_main_window(app);
                            } else {
                                let _ = window.hide();
                            }
                        }
                    }
                })
                .build(app)?;

            if app.get_webview_window("main").is_some() {
                focus_main_window(app.handle());
                log::info!("Main window shown and focused");
            } else {
                log::warn!("Main window not found");
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::launch_rustfs,
            commands::stop_rustfs,
            commands::validate_config,
            commands::check_missing_data_directories,
            commands::create_data_directory,
            commands::get_app_logs,
            commands::get_rustfs_logs,
            commands::diagnose_rustfs_binary,
            commands::check_tcp_connection,
            commands::is_rustfs_process_running,
            commands::get_runtime_status,
            commands::get_app_version_info,
            commands::open_service_url,
            commands::check_for_update,
            commands::install_update,
            commands::check_rustfs_update,
            commands::install_rustfs_update
        ])
        .build(tauri::generate_context!())
        .expect("error building tauri application")
        .run(|app_handle, event| match event {
            tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit => {
                state::terminate_rustfs_process();
            }
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => {
                focus_main_window(app_handle);
            }
            _ => {
                let _ = app_handle;
            }
        });
}

#[cfg(test)]
mod tests {
    use super::tray_click_should_show;

    #[test]
    fn tray_click_restores_a_hidden_or_minimized_window() {
        assert!(tray_click_should_show(false, false));
        assert!(tray_click_should_show(true, true));
        assert!(!tray_click_should_show(true, false));
    }
}
