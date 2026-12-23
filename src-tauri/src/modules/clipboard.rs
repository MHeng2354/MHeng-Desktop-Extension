use super::store;
use std::{thread, time::Duration};
use tauri::AppHandle;

const MAX: usize = 100;

/// Poll the system clipboard and keep a history of text copies.
pub fn start_watcher(app: AppHandle) {
    thread::spawn(move || {
        let Ok(mut cb) = arboard::Clipboard::new() else { return };
        let mut hist: Vec<String> = store::load(&app, "clipboard");
        let mut last = hist.first().cloned().unwrap_or_default();
        loop {
            if let Ok(text) = cb.get_text() {
                if !text.trim().is_empty() && text != last {
                    hist.retain(|t| t != &text);
                    hist.insert(0, text.clone());
                    hist.truncate(MAX);
                    let _ = store::save(&app, "clipboard", &hist);
                    last = text;
                }
            }
            thread::sleep(Duration::from_millis(700));
        }
    });
}

#[tauri::command]
pub fn clipboard_list(app: AppHandle) -> Vec<String> {
    store::load(&app, "clipboard")
}

#[tauri::command]
pub fn clipboard_paste(text: String) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut c| c.set_text(text))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clipboard_clear(app: AppHandle) -> Result<(), String> {
    store::save(&app, "clipboard", &Vec::<String>::new())
}
