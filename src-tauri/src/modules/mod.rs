//! Each tool is a module. To add one: create a file here that exposes a
//! `Module` descriptor, add it to `all()`, and give it a panel in `ui/modules/`.

pub mod clipboard;
pub mod launcher;
pub mod notes;
mod store;

use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct Module {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub fn all() -> Vec<Module> {
    vec![
        Module { id: "notes", name: "Quick notes", description: "Notes and to-dos" },
        Module { id: "clipboard", name: "Clipboard history", description: "Search and re-paste" },
        Module { id: "launcher", name: "Launcher", description: "Apps, folders and sites" },
        Module { id: "monitor", name: "System monitor", description: "CPU, memory, battery, network" },
        Module { id: "capture", name: "Screenshot text", description: "Snip and copy text" },
        Module { id: "utils", name: "Utilities", description: "Currency, colour picker" },
    ]
}

#[tauri::command]
pub fn list_modules() -> Vec<Module> {
    all()
}
