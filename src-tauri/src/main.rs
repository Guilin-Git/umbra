// Impede a janela de console extra no Windows em builds de release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod platform;
mod tray;

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        // Só uma instância por vez: duas mexendo no túnel causariam conflito.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let state = platform::build_state(app.handle())?;
            app.manage(state);
            tray::create(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Fechar a janela só a esconde: o túnel continua na bandeja.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::import_profile,
            commands::remove_profile,
            commands::connect,
            commands::disconnect,
            commands::install_wiresock,
            commands::get_log,
            commands::export_log,
        ])
        .build(tauri::generate_context!())
        .expect("falha ao iniciar o Umbra")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                commands::shutdown(app);
            }
        });
}
