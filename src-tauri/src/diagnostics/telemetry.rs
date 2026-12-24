use serde::Serialize;
use std::{fs, time::{SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameTelemetry {
    pub connected: bool,
    pub fps: Option<u32>,
    pub frame_time_ms: Option<f32>,
    pub cpu_percent: Option<f32>,
    pub memory_mb: Option<u64>,
    pub updated_at: Option<u64>,
    pub message: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct TelemetryFile { fps: u32, #[serde(default)] frame_time_ms: Option<f32>, #[serde(default)] cpu_percent: Option<f32>, #[serde(default)] memory_mb: Option<u64>, timestamp: u64 }

#[tauri::command]
pub async fn get_game_telemetry(app: AppHandle) -> Result<GameTelemetry, String> {
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis").join("telemetry.json");
    let raw = match fs::read_to_string(path) {
        Ok(value) => value,
        Err(_) => return Ok(GameTelemetry { connected:false, fps:None, frame_time_ms:None, cpu_percent:None, memory_mb:None, updated_at:None, message:"Ожидает подключение игрового telemetry-моста".into() }),
    };
    let data: TelemetryFile = serde_json::from_str(&raw).map_err(|e| format!("Некорректный telemetry.json: {e}"))?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let fresh = now.saturating_sub(data.timestamp) <= 8;
    Ok(GameTelemetry { connected:fresh, fps:if fresh {Some(data.fps)} else {None}, frame_time_ms:if fresh {data.frame_time_ms} else {None}, cpu_percent:if fresh {data.cpu_percent} else {None}, memory_mb:if fresh {data.memory_mb} else {None}, updated_at:Some(data.timestamp), message:if fresh {"Игровые данные обновляются".into()} else {"Данные устарели — игра не передаёт телеметрию".into()} })
}
