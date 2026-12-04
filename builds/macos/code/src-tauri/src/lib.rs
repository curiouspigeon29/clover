mod chrome;
mod commands;
mod error;
mod process;
mod profiles;
mod proxy;
mod proxy_relay;

use process::{AppState, spawn_watcher};
use tauri::{Emitter, Manager};
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .setup(|app| {
            spawn_watcher(app.handle().clone());
            let about = MenuItemBuilder::with_id("about", "About Clover").build(app)?;
            let new_profile = MenuItemBuilder::with_id("new-profile", "New Profile")
                .accelerator("CmdOrCtrl+N")
                .build(app)?;
            let search = MenuItemBuilder::with_id("search", "Search")
                .accelerator("CmdOrCtrl+F")
                .build(app)?;
            let app_menu = SubmenuBuilder::new(app, "Clover")
                .item(&about)
                .separator()
                .item(&PredefinedMenuItem::quit(app, None)?)
                .build()?;
            let file_menu = SubmenuBuilder::new(app, "File")
                .item(&new_profile)
                .item(&search)
                .build()?;
            let menu = MenuBuilder::new(app)
                .item(&app_menu)
                .item(&file_menu)
                .build()?;
            app.set_menu(menu)?;
            Ok(())
        })
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            let _ = app.emit("clover-menu", id);
        })
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::Destroyed)
                && let Some(state) = window.try_state::<AppState>()
            {
                state.stop_all_relays();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::profiles::list_profiles,
            commands::profiles::create_profile,
            commands::profiles::update_profile,
            commands::profiles::clone_profile,
            commands::profiles::delete_profile,
            commands::profiles::reset_store,
            commands::profiles::export_profiles,
            commands::profiles::import_profiles,
            commands::profiles::reveal_data_dir,
            commands::profiles::app_version,
            commands::chrome::chrome_status,
            commands::chrome::set_chrome_path,
            commands::chrome::launch_profile,
            commands::chrome::stop_profile,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Clover");
}
