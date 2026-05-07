use tauri::State;

use crate::db::{Database, DaySummary, Session};
use crate::gnome_extension::{self, GnomeIntegrationStatus};

#[tauri::command]
pub fn get_current_session(db: State<'_, Database>) -> Result<Option<Session>, String> {
    db.current_session()
}

#[tauri::command]
pub fn get_sessions(db: State<'_, Database>, from: i64, to: i64) -> Result<Vec<Session>, String> {
    db.sessions(from, to)
}

#[tauri::command]
pub fn get_daily_summary(db: State<'_, Database>, date: String) -> Result<DaySummary, String> {
    db.daily_summary(&date)
}

#[tauri::command]
pub fn get_gnome_integration_status() -> Result<GnomeIntegrationStatus, String> {
    gnome_extension::get_status()
}

#[tauri::command]
pub fn install_gnome_extension() -> Result<GnomeIntegrationStatus, String> {
    gnome_extension::install_extension()
}

#[tauri::command]
pub fn enable_gnome_extension() -> Result<GnomeIntegrationStatus, String> {
    gnome_extension::enable_extension()
}
