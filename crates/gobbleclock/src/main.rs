#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod reminders;
mod store;
mod updates;

use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, WindowEvent};

pub const MAIN_WINDOW: &str = "main";
/// Older app IDs, newest first. Their data is copied to the new folder on first start.
const CAPTAIN_ID: &str = "com.thecaptaindumbass.gobbleclock";
const ORIGINAL_ID: &str = "dev.quietwire.gobbleclock";
const LEGACY_IDS: [&str; 2] = [CAPTAIN_ID, ORIGINAL_ID];

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let new_dir = app.path().app_data_dir()?;
            let data_dir = app.path().data_dir()?;
            let old_dirs = LEGACY_IDS.map(|id| data_dir.join(id));
            let (dir, migration_error) = store::choose_data_dir(&new_dir, &old_dirs);
            if let Some(e) = migration_error {
                eprintln!("gobbleclock: {e}");
            }
            std::fs::create_dir_all(&dir)?;
            let data = store::Data::load(&dir);
            app.manage(commands::AppState { dir: dir.clone(), data: Mutex::new(data) });
            reminders::start(app.handle().clone());
            updates::start_timer(dir.clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<commands::AppState>();
                let cooking = state.data.lock().map(|d| d.active.is_some()).unwrap_or(false);
                if window.label() == MAIN_WINDOW && cooking {
                    api.prevent_close();
                    let _ = window.emit("close-requested", ());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::load_state,
            commands::save_settings,
            commands::save_history,
            commands::start_cook,
            commands::stop_cook,
            commands::test_reminder,
            commands::export_schedule,
            commands::print_page,
            commands::open_link,
            commands::get_update_state,
            commands::check_updates_now,
            commands::get_update_consent,
            commands::set_update_consent,
            commands::get_update_check_interval,
            commands::set_update_check_interval,
            commands::quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Gobble Clock");
}
