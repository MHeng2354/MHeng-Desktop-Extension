# MHeng Desktop Extension

A lightweight Windows tray app built with Tauri 2. Click the tray icon or press ``Ctrl+Shift+` `` to open the panel.

## Status
Step 1 done: tray icon, popup panel, global hotkey, autostart plugin and a module list. The tools themselves come next (notes, clipboard, launcher, system monitor, screenshot text, utilities), then Spotify, MCP and a phone connection.

## Develop
Needs Node, Rust and the Tauri prerequisites for your OS.

    npm install
    npm run dev

## Adding a tool
Add a `Module` entry in `src-tauri/src/modules/mod.rs` and a panel in `ui/`.
