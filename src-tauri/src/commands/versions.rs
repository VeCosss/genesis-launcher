use crate::core::versions::{fetch_manifest, VersionManifest};
use tauri::AppHandle;

#[tauri::command]
pub async fn get_version_manifest(_app: AppHandle) -> Result<VersionManifest, String> {
    fetch_manifest().await.map_err(|e| e.to_string())
}
