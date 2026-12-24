use md5;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager};
use zip::ZipArchive;

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const ASSET_BASE: &str = "https://resources.download.minecraft.net";
static GAME_RUNNING: AtomicBool = AtomicBool::new(false);
static LAUNCH_IN_PROGRESS: AtomicBool = AtomicBool::new(false);
static CANCEL_LAUNCH: AtomicBool = AtomicBool::new(false);

pub fn ensure_game_stopped_for_library_change() -> Result<(), String> {
    if GAME_RUNNING.load(Ordering::SeqCst) || LAUNCH_IN_PROGRESS.load(Ordering::SeqCst) {
        return Err("Сначала полностью закрой Minecraft и дождись завершения подготовки запуска.".into());
    }
    Ok(())
}

struct LaunchGuard;
impl Drop for LaunchGuard {
    fn drop(&mut self) {
        LAUNCH_IN_PROGRESS.store(false, Ordering::SeqCst);
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchStarted {
    pub version_id: String,
    pub game_dir: String,
    pub log_path: String,
    pub mode: String,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct GameLogEvent {
    stream: String,
    line: String,
    timestamp: u64,
}


#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LaunchProgress {
    pub percent: u8,
    pub stage: String,
    pub current_file: String,
    pub speed_bytes_per_sec: u64,
    pub completed: u64,
    pub total: u64,
}

fn emit_launch_progress(app: &AppHandle, progress: LaunchProgress) {
    let _ = app.emit("launch-progress", progress);
}

fn check_launch_cancelled() -> Result<(), String> {
    if CANCEL_LAUNCH.load(Ordering::SeqCst) {
        Err("Загрузка отменена пользователем.".into())
    } else {
        Ok(())
    }
}

async fn download_step(
    app: &AppHandle, client: &reqwest::Client, url: &str, destination: &Path,
    expected_sha1: Option<&str>, done: &mut u64, total: u64, stage: &str, label: &str,
) -> Result<(), String> {
    check_launch_cancelled()?;
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    // Reuse a cached file only when it is present and passes its checksum (if supplied).
    if destination.exists() {
        let valid = if let Some(expected) = expected_sha1 {
            let bytes = fs::read(destination).map_err(|e| e.to_string())?;
            format!("{:x}", Sha1::digest(&bytes)).eq_ignore_ascii_case(expected)
        } else {
            fs::metadata(destination).map(|m| m.len() > 0).unwrap_or(false)
        };
        if valid {
            *done += 1;
            let percent = if total == 0 { 100 } else { ((*done * 100) / total).min(100) as u8 };
            emit_launch_progress(app, LaunchProgress {
                percent, stage: stage.into(), current_file: format!("Проверено: {label}"),
                speed_bytes_per_sec: 0, completed: *done, total,
            });
            return Ok(());
        }
    }

    check_launch_cancelled()?;
    let percent_before = if total == 0 { 0 } else { ((*done * 100) / total).min(99) as u8 };
    emit_launch_progress(app, LaunchProgress {
        percent: percent_before, stage: stage.into(), current_file: label.into(),
        speed_bytes_per_sec: 0, completed: *done, total,
    });
    let request = client.get(url).send();
    tokio::pin!(request);
    let response = loop {
        tokio::select! {
            result = &mut request => break result.map_err(|e| format!("Download failed: {url}: {e}"))?
                .error_for_status().map_err(|e| format!("HTTP error for {url}: {e}"))?,
            _ = tokio::time::sleep(std::time::Duration::from_millis(120)) => check_launch_cancelled()?,
        }
    };
    let file_size = response.content_length();
    let part_path = destination.with_file_name(format!(
        "{}.genesis-part", destination.file_name().and_then(|n| n.to_str()).unwrap_or("download")
    ));
    let _ = fs::remove_file(&part_path);
    let mut output = File::create(&part_path).map_err(|e| e.to_string())?;
    let started = Instant::now();
    let mut last_emit = Instant::now();
    let mut received = 0u64;
    let mut hasher = Sha1::new();

    let transfer_result: Result<(), String> = async {
        let mut response = response;
        loop {
            let next_chunk = tokio::select! {
                result = response.chunk() => result.map_err(|e| format!("Download stream failed: {e}"))?,
                _ = tokio::time::sleep(std::time::Duration::from_millis(120)) => {
                    check_launch_cancelled()?;
                    continue;
                }
            };
            let Some(chunk) = next_chunk else { break; };
            check_launch_cancelled()?;
            output.write_all(&chunk).map_err(|e| e.to_string())?;
            hasher.update(&chunk);
            received += chunk.len() as u64;

            if last_emit.elapsed().as_millis() >= 120 {
                let fraction = file_size.map(|size| if size > 0 { (received as f64 / size as f64).min(0.999) } else { 0.0 }).unwrap_or(0.0);
                let percent = if total == 0 { 0 } else {
                    (((*done as f64 + fraction) / total as f64) * 100.0).floor().clamp(0.0, 99.0) as u8
                };
                let speed = (received as f64 / started.elapsed().as_secs_f64().max(0.001)) as u64;
                emit_launch_progress(app, LaunchProgress {
                    percent, stage: stage.into(), current_file: label.into(),
                    speed_bytes_per_sec: speed, completed: *done, total,
                });
                last_emit = Instant::now();
            }
        }
        output.flush().map_err(|e| e.to_string())?;
        check_launch_cancelled()?;
        if let Some(expected) = expected_sha1 {
            let actual = format!("{:x}", hasher.finalize());
            if !actual.eq_ignore_ascii_case(expected) {
                return Err(format!("SHA-1 mismatch for {url}"));
            }
        }
        Ok(())
    }.await;

    if let Err(error) = transfer_result {
        drop(output);
        let _ = fs::remove_file(&part_path);
        return Err(error);
    }
    drop(output);
    if destination.exists() { fs::remove_file(destination).map_err(|e| e.to_string())?; }
    fs::rename(&part_path, destination).map_err(|e| format!("Cannot finalize download {}: {e}", destination.display()))?;

    *done += 1;
    let percent = if total == 0 { 100 } else { ((*done * 100) / total).min(100) as u8 };
    let speed = (received as f64 / started.elapsed().as_secs_f64().max(0.001)) as u64;
    emit_launch_progress(app, LaunchProgress {
        percent, stage: stage.into(), current_file: label.into(),
        speed_bytes_per_sec: speed, completed: *done, total,
    });
    Ok(())
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GameExitEvent {
    pub version_id: String,
    pub success: bool,
    pub exit_code: Option<i32>,
    pub log_path: String,
    pub diagnosis: Vec<String>,
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn write_log(app: &AppHandle, stream: &str, line: &str) {
    let event = GameLogEvent { stream: stream.to_string(), line: line.to_string(), timestamp: now_unix() };
    if let Ok(root) = app.path().app_data_dir() {
        let log_dir = root.join("Genesis").join("logs");
        let _ = fs::create_dir_all(&log_dir);
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_dir.join("launcher.log")) {
            let _ = writeln!(file, "[{}] [{}] {}", event.timestamp, stream, line);
        }
    }
    let _ = app.emit("game-log", event);
}

fn emit_exit(app: &AppHandle, event: GameExitEvent) {
    if let Ok(root) = app.path().app_data_dir() {
        let log_dir = root.join("Genesis").join("logs");
        let _ = fs::create_dir_all(&log_dir);
        if let Ok(bytes) = serde_json::to_vec_pretty(&event) { let _ = fs::write(log_dir.join("last-exit.json"), bytes); }
        if let Ok(mut history) = OpenOptions::new().create(true).append(true).open(log_dir.join("history.jsonl")) {
            if let Ok(line) = serde_json::to_string(&event) { let _ = writeln!(history, "{line}"); }
        }
    }
    let _ = app.emit("game-exited", event);
}

fn safe_relative(value: &str) -> Result<PathBuf, String> {
    if value.contains('\\') || value.contains(':') { return Err(format!("Unsafe relative path in Minecraft metadata: {value}")); }
    let path = Path::new(value);
    if path.components().any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_))) {
        return Err(format!("Unsafe relative path in Minecraft metadata: {value}"));
    }
    Ok(path.to_path_buf())
}

async fn fetch_bytes(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let request = async {
        let response = client.get(url).send().await.map_err(|e| format!("Download failed: {url}: {e}"))?;
        let response = response.error_for_status().map_err(|e| format!("HTTP error for {url}: {e}"))?;
        response.bytes().await.map(|b| b.to_vec()).map_err(|e| format!("Cannot read download {url}: {e}"))
    };
    tokio::pin!(request);
    loop {
        tokio::select! {
            result = &mut request => return result,
            _ = tokio::time::sleep(std::time::Duration::from_millis(120)) => check_launch_cancelled()?,
        }
    }
}


fn os_name() -> &'static str {
    if cfg!(target_os = "windows") { "windows" } else if cfg!(target_os = "macos") { "osx" } else { "linux" }
}

fn rule_matches(rule: &Value) -> bool {
    if let Some(os) = rule.get("os") {
        let expected = os.get("name").and_then(Value::as_str);
        if let Some(name) = expected { if name != os_name() { return false; } }
        if let Some(arch) = os.get("arch").and_then(Value::as_str) {
            let current = if cfg!(target_arch = "x86_64") { "x86_64" } else if cfg!(target_arch = "x86") { "x86" } else { "aarch64" };
            if arch != current { return false; }
        }
    }
    if let Some(features) = rule.get("features").and_then(Value::as_object) {
        if features.values().any(|value| value.as_bool() == Some(true)) { return false; }
    }
    true
}

fn rules_allow(value: &Value) -> bool {
    let Some(rules) = value.get("rules").and_then(Value::as_array) else { return true; };
    let mut allowed = false;
    for rule in rules {
        if rule_matches(rule) {
            allowed = rule.get("action").and_then(Value::as_str) == Some("allow");
        }
    }
    allowed
}

fn flatten_arg(value: &Value) -> Vec<String> {
    if let Some(s) = value.as_str() { return vec![s.to_string()]; }
    if let Some(array) = value.as_array() { return array.iter().flat_map(flatten_arg).collect(); }
    if value.is_object() && rules_allow(value) { return flatten_arg(&value["value"]); }
    Vec::new()
}

fn offline_uuid(name: &str) -> String {
    let digest = md5::compute(format!("OfflinePlayer:{name}"));
    let mut b = digest.0;
    b[6] = (b[6] & 0x0f) | 0x30;
    b[8] = (b[8] & 0x3f) | 0x80;
    format!("{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0],b[1],b[2],b[3],b[4],b[5],b[6],b[7],b[8],b[9],b[10],b[11],b[12],b[13],b[14],b[15])
}

fn extract_natives(archive_path: &Path, destination: &Path, excludes: &[String]) -> Result<(), String> {
    let file = File::open(archive_path).map_err(|e| e.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid native library archive: {e}"))?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let Some(relative) = entry.enclosed_name() else { continue; };
        let name = relative.to_string_lossy().replace('\\', "/");
        if name.starts_with("META-INF/") || excludes.iter().any(|prefix| name.starts_with(prefix)) { continue; }
        let target = destination.join(relative);
        if entry.is_dir() { fs::create_dir_all(&target).map_err(|e| e.to_string())?; continue; }
        if let Some(parent) = target.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        let mut output = File::create(&target).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut output).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn default_minecraft_dir() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    { return std::env::var_os("APPDATA").map(|v| PathBuf::from(v).join(".minecraft")).ok_or("Не найдена переменная APPDATA".into()); }
    #[cfg(target_os = "macos")]
    { return std::env::var_os("HOME").map(|v| PathBuf::from(v).join("Library/Application Support/minecraft")).ok_or("Не найдена переменная HOME".into()); }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    { return std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".minecraft")).ok_or("Не найдена переменная HOME".into()); }
}

async fn prepare_game(app: &AppHandle, version_id: &str) -> Result<(PathBuf, PathBuf, Value), String> {
    check_launch_cancelled()?;
    emit_launch_progress(app, LaunchProgress { percent: 1, stage: "Подготовка".into(), current_file: "Проверяем манифест Minecraft".into(), speed_bytes_per_sec: 0, completed: 0, total: 0 });
    if version_id.trim().is_empty() || version_id.contains('/') || version_id.contains('\\') || version_id == "." || version_id == ".." {
        return Err("Invalid Minecraft version identifier".into());
    }
    let root = default_minecraft_dir()?;
    let versions_dir = root.join("versions");
    let version_dir = versions_dir.join(version_id);
    fs::create_dir_all(&version_dir).map_err(|e| e.to_string())?;
    let json_path = version_dir.join(format!("{version_id}.json"));
    let client = reqwest::Client::builder().user_agent("GenesisLauncher/0.2").timeout(std::time::Duration::from_secs(300)).build().map_err(|e| e.to_string())?;

    if !json_path.exists() {
        write_log(app, "INFO", &format!("Получаем официальный манифест Minecraft для {version_id}"));
        let manifest_bytes = fetch_bytes(&client, MANIFEST_URL).await?;
        check_launch_cancelled()?;
        let manifest: Value = serde_json::from_slice(&manifest_bytes).map_err(|e| e.to_string())?;
        let entry = manifest["versions"].as_array().and_then(|list| list.iter().find(|v| v["id"].as_str() == Some(version_id)))
            .ok_or_else(|| format!("Версия {version_id} отсутствует в официальном манифесте"))?;
        let metadata_url = entry["url"].as_str().ok_or("Version metadata URL missing")?;
        let metadata = fetch_bytes(&client, metadata_url).await?;
        check_launch_cancelled()?;
        fs::write(&json_path, metadata).map_err(|e| e.to_string())?;
    }
    let metadata: Value = serde_json::from_slice(&fs::read(&json_path).map_err(|e| e.to_string())?).map_err(|e| format!("Invalid version metadata: {e}"))?;
    if metadata.get("inheritsFrom").is_some() {
        return Err("Эта версия наследуется от другого загрузчика. Stage 4 пока запускает чистые Vanilla-версии; для Forge/Fabric нужен отдельный installer загрузчика.".into());
    }
    let _main_class = metadata["mainClass"].as_str().ok_or("mainClass missing in version metadata")?;
    let asset_index = &metadata["assetIndex"];
    let asset_id = asset_index["id"].as_str().ok_or("assetIndex.id missing")?;
    let asset_url = asset_index["url"].as_str().ok_or("assetIndex.url missing")?;
    let asset_index_path = root.join("assets").join("indexes").join(format!("{asset_id}.json"));

    // Download the small asset index first so we can count the real asset files.
    let mut total_work: u64 = 1; // asset index
    if let Some(libraries) = metadata["libraries"].as_array() {
        for library in libraries {
            if !rules_allow(library) { continue; }
            if let Some(artifact) = library.pointer("/downloads/artifact") {
                if artifact["path"].as_str().is_some() && artifact["url"].as_str().is_some() { total_work += 1; }
            }
            if let Some(template) = library["natives"][os_name()].as_str() {
                let arch = if cfg!(target_arch = "x86_64") { "64" } else { "32" };
                let classifier = template.replace("${arch}", arch);
                if let Some(native) = library.pointer("/downloads/classifiers").and_then(|c| c.get(&classifier)) {
                    if native["path"].as_str().is_some() && native["url"].as_str().is_some() { total_work += 1; }
                }
            }
        }
    }
    if metadata.pointer("/logging/client/file/id").and_then(Value::as_str).is_some()
        && metadata.pointer("/logging/client/file/url").and_then(Value::as_str).is_some() { total_work += 1; }
    let mut completed: u64 = 0;
    emit_launch_progress(app, LaunchProgress { percent: 1, stage: "Индекс ресурсов".into(), current_file: format!("Получаем {asset_id}.json"), speed_bytes_per_sec: 0, completed, total: 0 });
    download_step(app, &client, asset_url, &asset_index_path, asset_index["sha1"].as_str(), &mut completed, 1_000_000, "Индекс ресурсов", &format!("{asset_id}.json")).await?;
    let index: Value = serde_json::from_slice(&fs::read(&asset_index_path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let asset_count = index["objects"].as_object().map(|objects| objects.len() as u64).unwrap_or(0);
    total_work += 1 + asset_count; // client JAR + all indexed assets
    emit_launch_progress(app, LaunchProgress { percent: ((completed * 100) / total_work).min(99) as u8, stage: "Подготовка".into(), current_file: format!("Найдено файлов: {total_work}"), speed_bytes_per_sec: 0, completed, total: total_work });
    let client_download = &metadata["downloads"]["client"];
    let client_url = client_download["url"].as_str().ok_or("Client JAR URL missing")?;
    let client_sha = client_download["sha1"].as_str();
    let client_jar = version_dir.join(format!("{version_id}.jar"));
    write_log(app, "DOWNLOAD", &format!("Проверка клиентского JAR для Minecraft {version_id}"));
    download_step(app, &client, client_url, &client_jar, client_sha, &mut completed, total_work, "Клиент Minecraft", &format!("{version_id}.jar")).await?;

    let libraries_dir = root.join("libraries");
    let natives_dir = version_dir.join("natives");
    fs::create_dir_all(&natives_dir).map_err(|e| e.to_string())?;
    if let Some(libraries) = metadata["libraries"].as_array() {
        for library in libraries {
            if !rules_allow(library) { continue; }
            let name = library["name"].as_str().unwrap_or("library");
            write_log(app, "DOWNLOAD", &format!("Проверка библиотеки {name}"));
            if let Some(artifact) = library.pointer("/downloads/artifact") {
                if let (Some(path), Some(url)) = (artifact["path"].as_str(), artifact["url"].as_str()) {
                    let relative = safe_relative(path)?;
                    let target = libraries_dir.join(relative);
                    download_step(app, &client, url, &target, artifact["sha1"].as_str(), &mut completed, total_work, "Библиотеки Java", path).await?;
                }
            }
            let native_key = format!("natives-{}", os_name());
            if let Some(classifier_template) = library["natives"][os_name()].as_str() {
                let arch = if cfg!(target_arch = "x86_64") { "64" } else { "32" };
                let classifier = classifier_template.replace("${arch}", arch);
                if let Some(native) = library.pointer("/downloads/classifiers").and_then(|c| c.get(&classifier)) {
                    if let (Some(path), Some(url)) = (native["path"].as_str(), native["url"].as_str()) {
                        let target = libraries_dir.join(safe_relative(path)?);
                        download_step(app, &client, url, &target, native["sha1"].as_str(), &mut completed, total_work, "Нативные библиотеки", path).await?;
                        let excludes = library.pointer("/extract/exclude").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>()).unwrap_or_default();
                        extract_natives(&target, &natives_dir, &excludes)?;
                    }
                } else {
                    write_log(app, "WARN", &format!("Native classifier {classifier} не найден для {name} ({native_key})"));
                }
            }
        }
    }

    if let Some(objects) = index["objects"].as_object() {
        let total = objects.len();
        for (number, object) in objects.values().enumerate() {
            let hash = object["hash"].as_str().ok_or("Invalid asset hash")?;
            if hash.len() < 2 || !hash.chars().all(|c| c.is_ascii_hexdigit()) { return Err("Invalid asset hash in version metadata".into()); }
            let destination = root.join("assets").join("objects").join(&hash[0..2]).join(hash);
            let url = format!("{ASSET_BASE}/{}/{}", &hash[0..2], hash);
            download_step(app, &client, &url, &destination, Some(hash), &mut completed, total_work, "Ресурсы Minecraft", &format!("assets/objects/{}/{}", &hash[0..2], hash)).await?;
            if number % 100 == 0 { write_log(app, "DOWNLOAD", &format!("Ресурсы Minecraft: {}/{}", number + 1, total)); }
        }
    }
    if let Some(logging_file) = metadata.pointer("/logging/client/file") {
        if let (Some(id), Some(url)) = (logging_file["id"].as_str(), logging_file["url"].as_str()) {
            let destination = root.join("assets").join("log_configs").join(safe_relative(id)?);
            download_step(app, &client, url, &destination, logging_file["sha1"].as_str(), &mut completed, total_work, "Конфигурация логирования", id).await?;
        }
    }
    check_launch_cancelled()?;
    emit_launch_progress(app, LaunchProgress { percent: if total_work == 0 { 100 } else { ((completed * 100) / total_work).min(100) as u8 }, stage: "Готово".into(), current_file: "Все игровые файлы подготовлены".into(), speed_bytes_per_sec: 0, completed, total: total_work });
    write_log(app, "INFO", &format!("Подготовка Vanilla Minecraft {version_id} завершена"));
    Ok((root, natives_dir, metadata))
}

fn substitutions(version_id: &str, player_name: &str, uuid: &str, root: &Path, natives: &Path, classpath: &str, asset_id: &str, log_config: &Path) -> HashMap<String, String> {
    let mut values = HashMap::new();
    values.insert("${auth_player_name}".into(), player_name.into());
    values.insert("${version_name}".into(), version_id.into());
    values.insert("${game_directory}".into(), root.to_string_lossy().to_string());
    values.insert("${assets_root}".into(), root.join("assets").to_string_lossy().to_string());
    values.insert("${assets_index_name}".into(), asset_id.into());
    values.insert("${auth_uuid}".into(), uuid.into());
    values.insert("${auth_access_token}".into(), "0".into());
    values.insert("${user_type}".into(), "legacy".into());
    values.insert("${version_type}".into(), "release".into());
    values.insert("${user_properties}".into(), "{}".into());
    values.insert("${clientid}".into(), "".into());
    values.insert("${auth_xuid}".into(), "".into());
    values.insert("${auth_session}".into(), "".into());
    values.insert("${game_assets}".into(), root.join("assets").join("virtual").join("legacy").to_string_lossy().to_string());
    values.insert("${quickPlayPath}".into(), "".into());
    values.insert("${quickPlaySingleplayer}".into(), "".into());
    values.insert("${quickPlayMultiplayer}".into(), "".into());
    values.insert("${quickPlayRealms}".into(), "".into());
    values.insert("${natives_directory}".into(), natives.to_string_lossy().to_string());
    values.insert("${launcher_name}".into(), "Genesis".into());
    values.insert("${launcher_version}".into(), env!("CARGO_PKG_VERSION").into());
    values.insert("${library_directory}".into(), root.join("libraries").to_string_lossy().to_string());
    values.insert("${classpath}".into(), classpath.into());
    values.insert("${classpath_separator}".into(), if cfg!(target_os = "windows") { ";" } else { ":" }.into());
    values.insert("${path}".into(), log_config.to_string_lossy().to_string());
    values
}

fn replace_vars(value: &str, values: &HashMap<String, String>) -> String {
    let mut result = value.to_string();
    for (key, replacement) in values { result = result.replace(key, replacement); }
    result
}

fn diagnosis(log: &str) -> Vec<String> {
    let lower = log.to_lowercase();
    let mut tips = Vec::new();
    if lower.contains("outofmemoryerror") || lower.contains("java heap space") || lower.contains("gc overhead limit exceeded") {
        tips.push("Похоже, игре не хватает RAM. Уменьши тяжёлые настройки или увеличь максимальную память в пределах доступной ОЗУ.".into());
    }
    if lower.contains("modresolutionexception") || lower.contains("mixin apply failed") || lower.contains("failed to load mod") || lower.contains("incompatible mod") {
        tips.push("Вероятен конфликт модов. Временно перемести последние добавленные моды из папки mods, затем возвращай их по одному.".into());
    }
    if lower.contains("resource pack") || lower.contains("failed to load pack") || lower.contains("texture atlas") {
        tips.push("Проверь ресурс-паки и шейдеры. Временно отключи их и запусти игру снова.".into());
    }
    if lower.contains("unsupportedclassversionerror") || lower.contains("class file version") || lower.contains("java version") {
        tips.push("Проверь версию Java. Для старых и новых версий Minecraft требуются разные поколения Java; выбери совместимую Java в настройках.".into());
    }
    if lower.contains("glfw") || lower.contains("opengl") || lower.contains("pixel format") || lower.contains("exception_access_violation") || lower.contains("-1073741819") {
        tips.push("Проверь драйвер видеокарты и обнови его с сайта производителя. На ноутбуке назначь Minecraft дискретную видеокарту.".into());
    }
    if lower.contains("could not find or load main class") || lower.contains("classnotfoundexception") {
        tips.push("Похоже, отсутствует библиотека или повреждён classpath. Повтори подготовку версии; если ошибка останется, пришли launcher.log.".into());
    }
    if tips.is_empty() {
        tips.push("Автоматически определить причину не удалось. Проверь последние строки лога, попробуй отключить недавно добавленные моды и ресурс-паки, затем отправь лог для разбора.".into());
    }
    tips
}

fn spawn_log_reader<R: Read + Send + 'static>(stream: &'static str, input: Option<R>, app: AppHandle, path: PathBuf, buffer: Arc<Mutex<String>>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        if let Some(input) = input {
            let reader = BufReader::new(input);
            for line in reader.lines().flatten() {
                if let Ok(mut text) = buffer.lock() { text.push_str(&line); text.push('\n'); }
                if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) { let _ = writeln!(file, "[{stream}] {line}"); }
                write_log(&app, stream, &line);
            }
        }
    })
}

fn set_launch_start_event(app: &AppHandle, version_id: &str) {
    let _ = app.emit("game-starting", version_id.to_string());
}

fn parse_custom_jvm_args(input: &str) -> Result<Vec<String>, String> {
    if input.len() > 8192 { return Err("Дополнительные JVM-аргументы слишком длинные (максимум 8192 байта).".into()); }
    if input.contains('\n') || input.contains('\r') { return Err("Каждый набор JVM-аргументов должен быть в одной строке.".into()); }
    let mut args = Vec::new();
    let mut token = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in input.chars() {
        if escaped { token.push(ch); escaped = false; continue; }
        if ch == '\\' && quote.is_some() { escaped = true; continue; }
        if ch == '\'' || ch == '"' {
            if quote == Some(ch) { quote = None; }
            else if quote.is_none() { quote = Some(ch); }
            else { token.push(ch); }
            continue;
        }
        if ch.is_whitespace() && quote.is_none() {
            if !token.is_empty() { args.push(std::mem::take(&mut token)); }
        } else { token.push(ch); }
    }
    if quote.is_some() { return Err("В дополнительных JVM-аргументах не закрыта кавычка.".into()); }
    if !token.is_empty() { args.push(token); }
    if args.len() > 128 { return Err("Слишком много дополнительных JVM-аргументов (максимум 128).".into()); }
    Ok(args)
}

#[tauri::command]
pub async fn launch_game(app: AppHandle, version_id: String, min_ram_gb: u8, max_ram_gb: u8, player_name: String, jvm_args: String) -> Result<LaunchStarted, String> {
    if GAME_RUNNING.load(Ordering::SeqCst) {
        write_log(&app, "WARN", "Повторный запуск отклонён: Minecraft уже работает");
        return Err("Minecraft уже запущен. Сначала закрой текущую игру.".into());
    }
    if LAUNCH_IN_PROGRESS.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        write_log(&app, "WARN", "Повторный запуск отклонён: подготовка Minecraft уже выполняется");
        return Err("Подготовка Minecraft уже выполняется. Дождись её завершения.".into());
    }
    let _launch_guard = LaunchGuard;
    if !(1..=16).contains(&min_ram_gb) || !(2..=64).contains(&max_ram_gb) || min_ram_gb > max_ram_gb {
        write_log(&app, "ERROR", &format!("Некорректные настройки RAM: Xms={min_ram_gb} ГБ, Xmx={max_ram_gb} ГБ"));
        return Err("Проверь RAM: минимум должен быть от 1 ГБ, максимум от 2 до 64 ГБ и не меньше минимума.".into());
    }
    let player_name = player_name.trim().to_string();
    if player_name.is_empty() || player_name.len() > 16 || !player_name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        write_log(&app, "ERROR", "Некорректный локальный ник игрока");
        return Err("Ник должен содержать 1–16 символов: латинские буквы, цифры или подчёркивание.".into());
    }
    let custom_jvm_args = parse_custom_jvm_args(&jvm_args)?;
    CANCEL_LAUNCH.store(false, Ordering::SeqCst);
    if let Ok(root) = app.path().app_data_dir() {
        let last_exit = root.join("Genesis").join("logs").join("last-exit.json");
        if last_exit.exists() { let _ = fs::remove_file(last_exit); }
    }
    set_launch_start_event(&app, &version_id);
    emit_launch_progress(&app, LaunchProgress { percent: 0, stage: "Запуск".into(), current_file: "Начинаем подготовку Minecraft".into(), speed_bytes_per_sec: 0, completed: 0, total: 0 });
    write_log(&app, "INFO", &format!("Подготовка Minecraft {version_id}; RAM {min_ram_gb}–{max_ram_gb} ГБ; игрок {player_name}"));
    let (root, natives, metadata) = match prepare_game(&app, &version_id).await {
        Ok(result) => result,
        Err(error) => {
            if error.contains("отменена пользователем") {
                write_log(&app, "INFO", "Пользователь отменил подготовку игры");
                emit_launch_progress(&app, LaunchProgress { percent: 0, stage: "Отменено".into(), current_file: "Загрузка отменена".into(), speed_bytes_per_sec: 0, completed: 0, total: 0 });
            } else { write_log(&app, "ERROR", &error); }
            return Err(error);
        }
    };
    check_launch_cancelled()?;
    let version_dir = root.join("versions").join(&version_id);
    let client_jar = version_dir.join(format!("{version_id}.jar"));
    let mut classpath = vec![client_jar.to_string_lossy().to_string()];
    if let Some(libraries) = metadata["libraries"].as_array() {
        for library in libraries {
            if !rules_allow(library) { continue; }
            if let Some(artifact) = library.pointer("/downloads/artifact") {
                if let Some(path) = artifact["path"].as_str() {
                    let file = root.join("libraries").join(safe_relative(path)?);
                    if file.exists() { classpath.push(file.to_string_lossy().to_string()); }
                }
            }
        }
    }
    let classpath = classpath.join(if cfg!(target_os = "windows") { ";" } else { ":" });
    let asset_id = metadata["assetIndex"]["id"].as_str().unwrap_or(&version_id);
    let uuid = offline_uuid(&player_name);
    let log_config = metadata.pointer("/logging/client/file/id").and_then(Value::as_str).and_then(|id| safe_relative(id).ok()).map(|id| root.join("assets").join("log_configs").join(id)).unwrap_or_else(|| root.join("assets").join("log_configs").join("client.xml"));
    let values = substitutions(&version_id, &player_name, &uuid, &root, &natives, &classpath, asset_id, &log_config);
    let mut args: Vec<String> = Vec::new();
    if let Some(jvm) = metadata.pointer("/arguments/jvm") { args.extend(flatten_arg(jvm).iter().map(|s| replace_vars(s, &values))); }
    if !args.iter().any(|a| a == "-cp" || a == "-classpath") {
        args.push(format!("-Djava.library.path={}", natives.to_string_lossy()));
        args.push("-cp".into());
        args.push(classpath.clone());
    }
    args.retain(|a| !a.starts_with("-Xms") && !a.starts_with("-Xmx"));
    args.push(format!("-Xms{}G", min_ram_gb));
    args.push(format!("-Xmx{}G", max_ram_gb));
    args.extend(custom_jvm_args);
    args.push(metadata["mainClass"].as_str().ok_or("mainClass missing")?.to_string());
    if let Some(game) = metadata.pointer("/arguments/game") {
        args.extend(flatten_arg(game).iter().map(|s| replace_vars(s, &values)));
    } else if let Some(legacy) = metadata["minecraftArguments"].as_str() {
        args.extend(legacy.split_whitespace().map(|s| replace_vars(s, &values)));
    } else {
        args.extend(["--username".into(), player_name.clone(), "--version".into(), version_id.clone(), "--gameDir".into(), root.to_string_lossy().to_string(), "--assetsDir".into(), root.join("assets").to_string_lossy().to_string(), "--assetIndex".into(), asset_id.into(), "--uuid".into(), uuid, "--accessToken".into(), "0".into(), "--userType".into(), "legacy".into()]);
    }
    for arg in &mut args { *arg = replace_vars(arg, &values); }
    check_launch_cancelled()?;
    let java = crate::java::resolve_java(&app, &version_id)?;
    let game_log_dir = root.join("logs");
    fs::create_dir_all(&game_log_dir).map_err(|e| e.to_string())?;
    let run_log = game_log_dir.join(format!("game-{version_id}-{}-{}.log", now_unix(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos()));
    fs::write(&run_log, format!("Genesis launch session\nVersion: {version_id}\nJava: {}\nRAM: {min_ram_gb}–{max_ram_gb} GB\n", java.display())).map_err(|e| format!("Не удалось создать игровой лог: {e}"))?;
    let pointer_dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis").join("logs");
    fs::create_dir_all(&pointer_dir).map_err(|e| e.to_string())?;
    fs::write(pointer_dir.join("active-game-log.path"), run_log.to_string_lossy().as_bytes()).map_err(|e| format!("Не удалось сохранить путь игрового лога: {e}"))?;
    check_launch_cancelled()?;
    if GAME_RUNNING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Err("Minecraft уже запущен. Сначала закрой текущую игру.".into());
    }
    let app_for_thread = app.clone();
    let version_for_thread = version_id.clone();
    let log_for_thread = run_log.clone();
    let game_root = root.clone();
    write_log(&app, "INFO", &format!("Запускаем Java: {}", java.display()));
    write_log(&app, "INFO", &format!("Game directory: {}", root.display()));
    thread::spawn(move || {
        let mut command = Command::new(&java);
        command.args(&args).current_dir(&game_root).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; command.creation_flags(0x08000000); }
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                GAME_RUNNING.store(false, Ordering::SeqCst);
                let message = format!("Не удалось запустить Java: {error}");
                write_log(&app_for_thread, "ERROR", &message);
                if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&log_for_thread) {
                    let _ = writeln!(file, "[LAUNCH ERROR] {message}");
                }
                emit_exit(&app_for_thread, GameExitEvent { version_id: version_for_thread, success: false, exit_code: None, log_path: log_for_thread.to_string_lossy().to_string(), diagnosis: vec!["Java не удалось запустить. Проверь, установлена ли Java, доступна ли она через PATH/JAVA_HOME и подходит ли её версия выбранному Minecraft.".into(), "Открой launcher.log и game-*.log в каталоге журналов Genesis для подробностей.".into()] });
                return;
            }
        };
        write_log(&app_for_thread, "INFO", "Процесс Minecraft запущен");
        let _ = app_for_thread.emit("game-started", version_for_thread.clone());
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let app_out = app_for_thread.clone();
        let app_err = app_for_thread.clone();
        let log_out = log_for_thread.clone();
        let log_err = log_for_thread.clone();
        let collected = Arc::new(Mutex::new(String::new()));
        let collected_out = collected.clone();
        let collected_err = collected.clone();
        let out_thread = spawn_log_reader("STDOUT", stdout, app_out, log_out, collected_out);
        let err_thread = spawn_log_reader("STDERR", stderr, app_err, log_err, collected_err);
        let status = child.wait();
        let _ = out_thread.join();
        let _ = err_thread.join();
        let (success, code) = match status { Ok(s) => (s.success(), s.code()), Err(_) => (false, None) };
        GAME_RUNNING.store(false, Ordering::SeqCst);
        let mut output = collected.lock().map(|s| s.clone()).unwrap_or_default();
        if !success {
            let crash_dir = game_root.join("crash-reports");
            if let Ok(entries) = fs::read_dir(crash_dir) {
                let mut reports = entries.flatten().filter(|e| e.path().is_file()).collect::<Vec<_>>();
                reports.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
                if let Some(latest) = reports.last() {
                    if let Ok(report) = fs::read_to_string(latest.path()) {
                        output.push_str("\n--- CRASH REPORT ---\n");
                        output.push_str(&report);
                        write_log(&app_for_thread, "CRASH_REPORT", &format!("Прочитан отчёт {}", latest.path().display()));
                    }
                }
            }
        }
        let tips = if success { vec!["Игра завершилась без ошибки. Если ты закрыл её вручную, это нормальное завершение.".into()] } else { diagnosis(&output) };
        write_log(&app_for_thread, if success { "INFO" } else { "ERROR" }, &format!("Minecraft завершился: success={success}, code={code:?}"));
        emit_exit(&app_for_thread, GameExitEvent { version_id: version_for_thread, success, exit_code: code, log_path: log_for_thread.to_string_lossy().to_string(), diagnosis: tips });
    });
    Ok(LaunchStarted { version_id, game_dir: root.to_string_lossy().to_string(), log_path: run_log.to_string_lossy().to_string(), mode: "offline".into() })
}

#[tauri::command]
pub fn cancel_game_launch() -> Result<(), String> {
    if GAME_RUNNING.load(Ordering::SeqCst) {
        return Err("Игра уже запущена; отменить можно только подготовку до запуска Java.".into());
    }
    CANCEL_LAUNCH.store(true, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub fn get_console_log(app: AppHandle) -> Result<String, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis").join("logs");
    fs::create_dir_all(&dir).map_err(|e| format!("Не удалось создать каталог журналов: {e}"))?;
    let mut combined = String::new();
    let launcher = dir.join("launcher.log");
    if launcher.exists() {
        combined.push_str("===== GENESIS LAUNCHER LOG =====\n");
        combined.push_str(&fs::read_to_string(&launcher).unwrap_or_else(|e| format!("Не удалось прочитать launcher.log: {e}")));
        combined.push('\n');
    }
    let game_logs_dir = default_minecraft_dir()?.join("logs");
    let mut game_logs = if game_logs_dir.is_dir() {
        fs::read_dir(&game_logs_dir).map_err(|e| e.to_string())?
            .flatten().map(|entry| entry.path())
            .filter(|path| path.file_name().and_then(|n| n.to_str()).map(|n| n.starts_with("game-") && n.ends_with(".log")).unwrap_or(false))
            .collect::<Vec<_>>()
    } else { Vec::new() };
    game_logs.sort_by_key(|path| fs::metadata(path).and_then(|m| m.modified()).ok());
    if let Some(latest) = game_logs.last() {
        combined.push_str(&format!("\n===== LAST GAME LOG: {} =====\n", latest.file_name().and_then(|n| n.to_str()).unwrap_or("game.log")));
        combined.push_str(&fs::read_to_string(latest).unwrap_or_else(|e| format!("Не удалось прочитать игровой лог: {e}")));
    }
    if combined.trim().is_empty() {
        combined.push_str("Консоль Genesis готова. Ошибки подготовки, Java и игровые логи появятся здесь.");
    }
    let lines: Vec<&str> = combined.lines().collect();
    Ok(lines.into_iter().rev().take(2000).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"))
}

#[tauri::command]
pub fn get_current_game_log(app: AppHandle) -> Result<String, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis").join("logs");
    let pointer = dir.join("active-game-log.path");
    if pointer.exists() {
        let raw_path = fs::read_to_string(&pointer).map_err(|e| format!("Не удалось прочитать путь игрового лога: {e}"))?;
        let path = PathBuf::from(raw_path.trim());
        if path.is_file() {
            return fs::read_to_string(&path).map_err(|e| format!("Не удалось прочитать текущий игровой лог: {e}"));
        }
    }
    get_console_log(app)
}

#[tauri::command]
pub fn get_last_game_exit(app: AppHandle) -> Result<Option<GameExitEvent>, String> {
    // Never present a previous session's exit while a new launch is being prepared or running.
    if LAUNCH_IN_PROGRESS.load(Ordering::SeqCst) || GAME_RUNNING.load(Ordering::SeqCst) {
        return Ok(None);
    }
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis").join("logs").join("last-exit.json");
    if !path.exists() { return Ok(None); }
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map(Some).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn diagnose_game_log(log_text: String) -> Vec<String> { diagnosis(&log_text) }
