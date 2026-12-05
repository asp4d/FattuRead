use invoice_core::InvoiceError;
use serde::{Deserialize, Serialize};
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, webview::NewWindowResponse};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UtilityWindow {
    Settings,
    About,
}

#[tauri::command]
pub async fn open_utility_window(
    window: WebviewWindow,
    kind: UtilityWindow,
) -> Result<(), InvoiceError> {
    let app = window.app_handle();
    let (label, page, title) = match kind {
        UtilityWindow::Settings => ("settings", "settings.html", "Settings"),
        UtilityWindow::About => ("about", "about.html", "About"),
    };

    if let Some(existing) = app.get_webview_window(label) {
        return existing.set_focus().map_err(|_| InvoiceError::Unavailable);
    }

    let path = format!("/{page}");
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title(title)
        .inner_size(400.0, 300.0)
        .min_inner_size(340.0, 260.0)
        .maximizable(false)
        .minimizable(false)
        .skip_taskbar(true)
        .center()
        .on_navigation(move |url| crate::local_navigation(url) && url.path() == path)
        .on_new_window(|_, _| NewWindowResponse::Deny);

    // On Linux, Tauri registers custom schemes once per data directory. Each incognito
    // window gets a new ephemeral context, so only the viewer uses that mode there.
    #[cfg(target_os = "linux")]
    let builder = builder.data_directory(
        app.path()
            .app_cache_dir()
            .map_err(|_| InvoiceError::Unavailable)?
            .join("utility-webview"),
    );
    #[cfg(not(target_os = "linux"))]
    let builder = builder.incognito(true);

    builder
        .parent(&window)
        .and_then(WebviewWindowBuilder::build)
        .map_err(|_| InvoiceError::Unavailable)?;
    Ok(())
}

#[derive(Serialize)]
pub struct AboutInfo {
    name: String,
    version: String,
}

#[tauri::command]
pub fn about_info(window: WebviewWindow) -> AboutInfo {
    AboutInfo {
        name: window
            .config()
            .product_name
            .clone()
            .unwrap_or_else(|| window.package_info().name.clone()),
        version: window.package_info().version.to_string(),
    }
}
