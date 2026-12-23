use super::store;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

#[derive(Serialize, Deserialize, Clone)]
pub struct Item {
    pub name: String,
    /// App path, folder path or URL.
    pub target: String,
}

#[tauri::command]
pub fn launcher_list(app: AppHandle) -> Vec<Item> {
    store::load(&app, "launcher")
}

#[tauri::command]
pub fn launcher_add(app: AppHandle, name: String, target: String) -> Result<Vec<Item>, String> {
    let mut v: Vec<Item> = store::load(&app, "launcher");
    v.push(Item { name, target });
    store::save(&app, "launcher", &v)?;
    Ok(v)
}

#[tauri::command]
pub fn launcher_remove(app: AppHandle, index: usize) -> Result<Vec<Item>, String> {
    let mut v: Vec<Item> = store::load(&app, "launcher");
    if index < v.len() {
        v.remove(index);
    }
    store::save(&app, "launcher", &v)?;
    Ok(v)
}

#[tauri::command]
pub fn launcher_open(app: AppHandle, target: String) -> Result<(), String> {
    let o = app.opener();
    if target.starts_with("http://") || target.starts_with("https://") {
        o.open_url(target, None::<&str>).map_err(|e| e.to_string())
    } else {
        o.open_path(target, None::<&str>).map_err(|e| e.to_string())
    }
}
