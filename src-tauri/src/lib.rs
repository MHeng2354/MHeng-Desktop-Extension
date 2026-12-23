mod modules;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

fn toggle_panel(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        if w.is_visible().unwrap_or(false) {
            let _ = w.hide();
        } else {
            let _ = w.show();
            let _ = w.set_focus();
        }
    }
}

pub fn run() {
    let hotkey = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Backquote);

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, sc, ev| {
                    if sc == &hotkey && ev.state() == ShortcutState::Pressed {
                        toggle_panel(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            modules::list_modules,
            modules::notes::notes_list,
            modules::notes::notes_add,
            modules::notes::notes_toggle,
            modules::notes::notes_delete,
            modules::launcher::launcher_list,
            modules::launcher::launcher_add,
            modules::launcher::launcher_remove,
            modules::launcher::launcher_open,
            modules::clipboard::clipboard_list,
            modules::clipboard::clipboard_paste,
            modules::clipboard::clipboard_clear,
        ])
        .setup(move |app| {
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            // A taken hotkey must not stop the app: the tray icon still works.
            if let Err(e) = app.global_shortcut().register(hotkey) {
                eprintln!("Could not register hotkey Ctrl+Shift+`: {e}");
            }
            modules::clipboard::start_watcher(app.handle().clone());

            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Desktop Extension (Ctrl+Shift+`)")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| {
                    if e.id.as_ref() == "quit" {
                        app.exit(0);
                    }
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = e
                    {
                        toggle_panel(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|w, ev| {
            // Hide the panel when it loses focus, like a popup.
            if let tauri::WindowEvent::Focused(false) = ev {
                let _ = w.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running app");
}
