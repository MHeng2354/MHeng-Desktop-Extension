use super::store;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

#[derive(Serialize, Deserialize, Clone)]
pub struct Note {
    pub id: u64,
    pub text: String,
    pub done: bool,
}

#[tauri::command]
pub fn notes_list(app: AppHandle) -> Vec<Note> {
    store::load(&app, "notes")
}

#[tauri::command]
pub fn notes_add(app: AppHandle, text: String) -> Result<Vec<Note>, String> {
    let mut v: Vec<Note> = store::load(&app, "notes");
    let id = v.iter().map(|n| n.id).max().unwrap_or(0) + 1;
    v.insert(0, Note { id, text, done: false });
    store::save(&app, "notes", &v)?;
    Ok(v)
}

#[tauri::command]
pub fn notes_toggle(app: AppHandle, id: u64) -> Result<Vec<Note>, String> {
    let mut v: Vec<Note> = store::load(&app, "notes");
    if let Some(n) = v.iter_mut().find(|n| n.id == id) {
        n.done = !n.done;
    }
    store::save(&app, "notes", &v)?;
    Ok(v)
}

#[tauri::command]
pub fn notes_delete(app: AppHandle, id: u64) -> Result<Vec<Note>, String> {
    let mut v: Vec<Note> = store::load(&app, "notes");
    v.retain(|n| n.id != id);
    store::save(&app, "notes", &v)?;
    Ok(v)
}
