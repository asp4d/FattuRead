use std::sync::Mutex;

use invoice_core::InvoiceError;
use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewWindow, Wry,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
};

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    It,
    Fr,
    De,
}

#[derive(Deserialize)]
struct Labels<'a> {
    menu_file: &'a str,
    menu_edit: &'a str,
    menu_help: &'a str,
    open: &'a str,
    print: &'a str,
    pdf: &'a str,
    menu_close: &'a str,
    menu_quit: &'a str,
    menu_copy: &'a str,
    menu_select_all: &'a str,
    menu_settings: &'a str,
    menu_about: &'a str,
}

impl Language {
    fn labels(self) -> tauri::Result<Labels<'static>> {
        let json = match self {
            Self::En => include_str!("../../frontend/locales/en.json"),
            Self::It => include_str!("../../frontend/locales/it.json"),
            Self::Fr => include_str!("../../frontend/locales/fr.json"),
            Self::De => include_str!("../../frontend/locales/de.json"),
        };
        Ok(serde_json::from_str(json)?)
    }
}

pub struct DesktopMenu {
    language: Language,
    open: MenuItem<Wry>,
    print: MenuItem<Wry>,
    pdf: MenuItem<Wry>,
    close: MenuItem<Wry>,
    settings: MenuItem<Wry>,
    about: MenuItem<Wry>,
}

pub fn install(viewer: &WebviewWindow) -> tauri::Result<()> {
    viewer.manage(Mutex::new(build_menu(viewer, Language::En, false, true)?));
    Ok(())
}

fn build_menu(
    viewer: &WebviewWindow,
    language: Language,
    document_open: bool,
    blocked: bool,
) -> tauri::Result<DesktopMenu> {
    let app = viewer.app_handle();
    let labels = language.labels()?;
    let can_use_document = document_open && !blocked;
    let open = MenuItem::with_id(app, "open", labels.open, !blocked, Some("CmdOrCtrl+O"))?;
    let print = MenuItem::with_id(
        app,
        "print",
        labels.print,
        can_use_document,
        Some("CmdOrCtrl+P"),
    )?;
    let pdf = MenuItem::with_id(app, "pdf", labels.pdf, can_use_document, None::<&str>)?;
    let close = MenuItem::with_id(
        app,
        "close",
        labels.menu_close,
        can_use_document,
        Some("CmdOrCtrl+W"),
    )?;
    let quit = MenuItem::with_id(app, "quit", labels.menu_quit, true, Some("CmdOrCtrl+Q"))?;
    let copy = PredefinedMenuItem::copy(app, Some(labels.menu_copy))?;
    let select_all = PredefinedMenuItem::select_all(app, Some(labels.menu_select_all))?;
    let settings = MenuItem::with_id(
        app,
        "settings",
        labels.menu_settings,
        !blocked,
        None::<&str>,
    )?;
    let about = MenuItem::with_id(app, "about", labels.menu_about, !blocked, None::<&str>)?;

    let file = Submenu::with_items(app, labels.menu_file, true, &[&open, &print, &pdf, &close])?;
    let edit = Submenu::with_items(
        app,
        labels.menu_edit,
        true,
        &[
            &copy,
            &select_all,
            &PredefinedMenuItem::separator(app)?,
            &settings,
        ],
    )?;
    let help = Submenu::with_items(app, labels.menu_help, true, &[&about])?;

    #[cfg(target_os = "macos")]
    {
        let name = app
            .config()
            .product_name
            .as_deref()
            .unwrap_or(&app.package_info().name);
        let application = Submenu::with_items(app, name, true, &[&quit])?;
        app.set_menu(Menu::with_items(app, &[&application, &file, &edit, &help])?)?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        file.append(&PredefinedMenuItem::separator(app)?)?;
        file.append(&quit)?;
        viewer.set_menu(Menu::with_items(app, &[&file, &edit, &help])?)?;
    }

    Ok(DesktopMenu {
        language,
        open,
        print,
        pdf,
        close,
        settings,
        about,
    })
}

impl DesktopMenu {
    fn set_enabled(&self, document_open: bool, blocked: bool) -> tauri::Result<()> {
        self.open.set_enabled(!blocked)?;
        self.settings.set_enabled(!blocked)?;
        self.about.set_enabled(!blocked)?;
        let can_use_document = document_open && !blocked;
        self.print.set_enabled(can_use_document)?;
        self.pdf.set_enabled(can_use_document)?;
        self.close.set_enabled(can_use_document)?;
        Ok(())
    }
}

#[tauri::command]
pub fn sync_desktop_menu(
    window: WebviewWindow,
    menu: State<'_, Mutex<DesktopMenu>>,
    language: Language,
    document_open: bool,
    blocked: bool,
) -> Result<(), InvoiceError> {
    let mut menu = menu.lock().map_err(|_| InvoiceError::Unavailable)?;
    if menu.language == language {
        return menu
            .set_enabled(document_open, blocked)
            .map_err(|_| InvoiceError::Unavailable);
    }

    // GTK renders submenu labels inside a custom widget that set_text cannot refresh.
    *menu = build_menu(&window, language, document_open, blocked)
        .map_err(|_| InvoiceError::Unavailable)?;
    Ok(())
}

pub fn handle_event(app: &AppHandle, event: MenuEvent) {
    #[cfg(target_os = "macos")]
    if event.id().as_ref() == "close" {
        for label in ["settings", "about"] {
            if let Some(window) = app.get_webview_window(label)
                && window.is_focused().unwrap_or(false)
            {
                let _ = window.close();
                return;
            }
        }
    }

    match event.id().as_ref() {
        "open" | "print" | "pdf" | "close" | "settings" | "about" => {
            let _ = app.emit_to("main", "desktop-menu-action", event.id().as_ref());
        }
        "quit" => app.exit(0),
        _ => (),
    }
}
