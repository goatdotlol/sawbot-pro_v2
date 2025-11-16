#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod drawing;

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            commands::process_image,
            commands::start_drawing,
            commands::stop_drawing,
            commands::pause_drawing,
            commands::capture_screenshot,
            commands::set_always_on_top,
            commands::detect_canvas,
            commands::get_color_palette,
        ])
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}