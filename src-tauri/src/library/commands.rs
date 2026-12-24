
use crate::library::{importer, models::{DetectedInstance, ImportOptions, ImportedInstance, ScanReport, ScanRequest}, scanner};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub async fn scan_minecraft_locations(request: ScanRequest) -> Result<ScanReport, String> {
    tauri::async_runtime::spawn_blocking(move || scanner::scan(request))
        .await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn import_minecraft_instance(app: AppHandle, options: ImportOptions, detected: DetectedInstance) -> Result<ImportedInstance, String> {
    let library_root = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis");
    tauri::async_runtime::spawn_blocking(move || importer::import(options, detected, library_root))
        .await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_library_instances(app: AppHandle) -> Result<Vec<ImportedInstance>, String> {
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis");
    tauri::async_runtime::spawn_blocking(move || importer::list(root))
        .await.map_err(|e| e.to_string())?
}
