use std::{path::PathBuf, sync::Mutex};

use invoice_core::InvoiceError;
use serde::Deserialize;
use tauri::{State, WebviewWindow, async_runtime::spawn_blocking};
use tauri_plugin_dialog::DialogExt;

use crate::file_open::{OpenedInvoice, read_invoice, read_sample};

pub struct StartupFile(pub Mutex<Option<PathBuf>>);

#[tauri::command]
pub async fn pick_invoice(window: WebviewWindow) -> Result<Option<OpenedInvoice>, InvoiceError> {
    spawn_blocking(move || {
        window
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter("XML", &["xml"])
            .blocking_pick_file()
            .map(|selection| {
                let path = selection
                    .into_path()
                    .map_err(|_| InvoiceError::InaccessibleFile)?;
                read_invoice(&path)
            })
            .transpose()
    })
    .await
    .map_err(|_| InvoiceError::Unavailable)?
}

#[tauri::command]
pub async fn startup_invoice(
    startup: State<'_, StartupFile>,
) -> Result<Option<OpenedInvoice>, InvoiceError> {
    let path = startup
        .0
        .lock()
        .map_err(|_| InvoiceError::Unavailable)?
        .take();
    let Some(path) = path else {
        return Ok(None);
    };
    spawn_blocking(move || read_invoice(&path))
        .await
        .map_err(|_| InvoiceError::Unavailable)?
        .map(Some)
}

#[tauri::command]
pub async fn sample_invoice() -> Result<OpenedInvoice, InvoiceError> {
    spawn_blocking(read_sample)
        .await
        .map_err(|_| InvoiceError::Unavailable)?
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuthorLink {
    Website,
    Github,
}

#[tauri::command]
pub async fn open_author_link(link: AuthorLink) -> Result<(), InvoiceError> {
    let url = match link {
        AuthorLink::Website => "https://spadini.dev",
        AuthorLink::Github => "https://github.com/asp4d",
    };
    spawn_blocking(move || open::that_detached(url))
        .await
        .map_err(|_| InvoiceError::Unavailable)?
        .map_err(|_| InvoiceError::Unavailable)
}
