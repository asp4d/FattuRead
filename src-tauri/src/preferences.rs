use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use invoice_core::InvoiceError;
use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager, WebviewWindow};

use crate::desktop_menu::Language;

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    fn native(self) -> Option<tauri::Theme> {
        match self {
            Self::System => None,
            Self::Light => Some(tauri::Theme::Light),
            Self::Dark => Some(tauri::Theme::Dark),
        }
    }
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Preferences {
    language: Option<Language>,
    theme: Theme,
}

fn preferences_path(window: &WebviewWindow) -> Result<PathBuf, InvoiceError> {
    window
        .path()
        .app_config_dir()
        .map(|dir| dir.join("preferences.json"))
        .map_err(|_| InvoiceError::Unavailable)
}

#[tauri::command]
pub fn load_preferences(window: WebviewWindow) -> Result<Preferences, InvoiceError> {
    let path = preferences_path(&window)?;
    let preferences: Preferences = File::open(path)
        .ok()
        .and_then(|file| serde_json::from_reader(file.take(1024)).ok())
        .unwrap_or_default();
    if window.label() == "main"
        && let Some(theme) = preferences.theme.native()
    {
        window.app_handle().set_theme(Some(theme));
    }
    Ok(preferences)
}

fn write_preferences(path: &Path, preferences: &Preferences) -> io::Result<()> {
    let bytes = serde_json::to_vec(preferences)?;
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let temporary = path.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        timestamp.as_nanos()
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let written = file.write_all(&bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[tauri::command]
pub fn save_preferences(
    window: WebviewWindow,
    preferences: Preferences,
) -> Result<(), InvoiceError> {
    let path = preferences_path(&window)?;
    write_preferences(&path, &preferences).map_err(|_| InvoiceError::Unavailable)?;
    let app = window.app_handle();
    app.set_theme(preferences.theme.native());
    for label in ["main", "about"] {
        let _ = app.emit_to(label, "preferences-changed", preferences);
    }
    Ok(())
}
