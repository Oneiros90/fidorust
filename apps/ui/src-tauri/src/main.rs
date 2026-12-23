#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod open_files;
mod pro_module;
mod system_fonts;

use open_files::PendingOpens;

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .manage(PendingOpens::from_command_line())
        .invoke_handler(tauri::generate_handler![
            system_fonts::system_mono_fonts,
            open_files::take_pending_opens,
            open_files::read_open_files,
            pro_module::fetch_pro_module
        ])
        .build(tauri::generate_context!())
        .expect("error while running FidoRust");

    app.run(|_app, _event| {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        if let tauri::RunEvent::Opened { urls } = _event {
            open_files::on_opened(_app, urls);
        }
    });
}
