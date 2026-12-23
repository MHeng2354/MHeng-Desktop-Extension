//! Tiny JSON-file persistence in the app data dir.
use serde::{de::DeserializeOwned, Serialize};
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};

fn path(app: &AppHandle, name: &str) -> PathBuf {
    let dir = app.path().app_data_dir().expect("no app data dir");
    let _ = fs::create_dir_all(&dir);
    dir.join(format!("{name}.json"))
}

pub fn load<T: DeserializeOwned + Default>(app: &AppHandle, name: &str) -> T {
    fs::read_to_string(path(app, name))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save<T: Serialize>(app: &AppHandle, name: &str, v: &T) -> Result<(), String> {
    let s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    fs::write(path(app, name), s).map_err(|e| e.to_string())
}
