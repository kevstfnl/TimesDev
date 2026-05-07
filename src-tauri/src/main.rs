mod classifier;
mod commands;
mod db;
mod gnome_extension;
mod tracker;

use commands::{
    enable_gnome_extension, get_current_session, get_daily_summary, get_gnome_integration_status,
    get_sessions, install_gnome_extension,
};
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_sql::Builder::default().build())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| error.to_string())?;
            std::fs::create_dir_all(&data_dir).map_err(|error| error.to_string())?;
            let database = db::init(&data_dir.join("timesdev.sqlite"))?;
            database.migrate()?;
            app.manage(database);
            tracker::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_current_session,
            get_sessions,
            get_daily_summary,
            get_gnome_integration_status,
            install_gnome_extension,
            enable_gnome_extension
        ])
        .run(tauri::generate_context!())
        .expect("error while running TimesDev");
}
