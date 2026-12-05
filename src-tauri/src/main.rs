#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod desktop_menu;
mod file_open;
mod preferences;
mod utility_windows;

use std::{path::PathBuf, sync::Mutex};
use tauri::webview::NewWindowResponse;
use tauri::{Manager, Url, WebviewWindowBuilder, WindowEvent, generate_context, generate_handler};

fn local_navigation(url: &Url) -> bool {
    matches!(
        (url.scheme(), url.host_str()),
        ("tauri", Some("localhost")) | ("http", Some("tauri.localhost"))
    ) && url.port().is_none()
}

fn main() -> tauri::Result<()> {
    let startup = std::env::args_os().nth(1).map(PathBuf::from);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(commands::StartupFile(Mutex::new(startup)))
        .setup(|app| {
            let config = &app.config().app.windows[0];
            let viewer = WebviewWindowBuilder::from_config(app, config)?
                .title(
                    app.config()
                        .product_name
                        .as_deref()
                        .unwrap_or(&app.package_info().name),
                )
                .on_navigation(local_navigation)
                .on_new_window(|_, _| NewWindowResponse::Deny)
                .build()?;
            desktop_menu::install(&viewer)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, WindowEvent::Destroyed) {
                for label in ["settings", "about"] {
                    if let Some(utility) = window.get_webview_window(label) {
                        let _ = utility.destroy();
                    }
                }
            }
        })
        .on_menu_event(desktop_menu::handle_event)
        .invoke_handler(generate_handler![
            commands::pick_invoice,
            commands::startup_invoice,
            commands::sample_invoice,
            commands::open_author_link,
            desktop_menu::sync_desktop_menu,
            preferences::load_preferences,
            preferences::save_preferences,
            utility_windows::open_utility_window,
            utility_windows::about_info,
        ])
        .run(generate_context!())
}
