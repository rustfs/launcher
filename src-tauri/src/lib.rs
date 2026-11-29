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
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};

/// Tooltip text. Windows UI Automation uses this as the NotifyItemIcon name,
/// so an empty string makes the tray icon invisible to screen readers.
const TRAY_ACCESSIBLE_NAME: &str = "RustFS Launcher";

fn focus_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn tray_accessible_name() -> &'static str {
    TRAY_ACCESSIBLE_NAME
}

/// Stop RustFS if this launcher started it, then exit the process.
///
/// `AppHandle::exit` runs the normal shutdown path, including the
/// single-instance plugin releasing its mutex. A later launch is a new
/// process, not a revival of this one.
fn quit_launcher(app: &tauri::AppHandle) {
    add_app_log("Quit requested, stopping RustFS and exiting".to_string());
    terminate_rustfs_process();
    app.exit(0);
}

/// Title-bar close exits on Windows and macOS. Hiding the window would leave
/// the process running after the user asked to close it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowCloseAction {
    Quit,
}

fn window_close_action() -> WindowCloseAction {
    WindowCloseAction::Quit
}

/// A minimized window still reports itself as visible. Clicking the tray in
/// that state should restore it; hiding it is only for a window the user can
/// already see.
fn tray_click_should_show(visible: bool, minimized: bool) -> bool {
    !visible || minimized
}

/// One physical click is a mouse-down followed by a mouse-up. Acting on both
/// hides the window and immediately shows it again.
fn tray_click_should_toggle(button: MouseButton, button_state: MouseButtonState) -> bool {
    button == MouseButton::Left && button_state == MouseButtonState::Up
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
                .tooltip(tray_accessible_name())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => quit_launcher(app),
                    "show" => focus_main_window(app),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button,
                        button_state,
                        ..
                    } = event
                    {
                        if !tray_click_should_toggle(button, button_state) {
                            return;
                        }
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
                // The only close action is quit. A new variant has to be handled
                // here, and the unit test rejects anything other than quit.
                let WindowCloseAction::Quit = window_close_action();
                // Own the close. Letting it through would destroy the window
                // while quit is still stopping RustFS.
                api.prevent_close();
                quit_launcher(window.app_handle());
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
    use super::{
        tray_accessible_name, tray_click_should_show, tray_click_should_toggle,
        window_close_action, WindowCloseAction,
    };
    use tauri::tray::{MouseButton, MouseButtonState};

    #[test]
    fn tray_click_restores_a_hidden_or_minimized_window() {
        assert!(tray_click_should_show(false, false));
        assert!(tray_click_should_show(true, true));
        assert!(!tray_click_should_show(true, false));
    }

    #[test]
    fn tray_click_toggles_once_on_left_button_up() {
        assert!(tray_click_should_toggle(
            MouseButton::Left,
            MouseButtonState::Up
        ));
        assert!(!tray_click_should_toggle(
            MouseButton::Left,
            MouseButtonState::Down
        ));
        assert!(!tray_click_should_toggle(
            MouseButton::Right,
            MouseButtonState::Up
        ));
    }

    #[test]
    fn closing_the_window_quits_instead_of_hiding() {
        assert_eq!(window_close_action(), WindowCloseAction::Quit);
    }

    #[test]
    fn tray_icon_has_an_accessible_name() {
        let name = tray_accessible_name();
        assert_eq!(name, "RustFS Launcher");
        assert!(!name.trim().is_empty());
    }
}
