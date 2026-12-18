//! Saved and shared configs, as Tauri commands: the logic lives in lumbak_core::backup, shared
//! with the native Settings. Export/import hand the value to the page, which writes or reads the
//! file the user picks.
use lumbak_core::backup;
use serde_json::Value;

#[tauri::command]
pub fn config_export() -> Value {
    backup::export()
}

#[tauri::command]
pub fn config_import(config: Value) -> Result<(), String> {
    backup::import(&config, &crate::adapter::dock_exe())
}

#[tauri::command]
pub fn profiles_list() -> Vec<String> {
    backup::list()
}

#[tauri::command]
pub fn profile_save(name: String, config: Option<Value>) -> Result<(), String> {
    backup::save(&name, config)
}

#[tauri::command]
pub fn profile_get(name: String) -> Result<Value, String> {
    backup::get(&name)
}

#[tauri::command]
pub fn profile_delete(name: String) -> Result<(), String> {
    backup::delete(&name)
}
