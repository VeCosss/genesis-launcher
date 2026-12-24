//! Java discovery, compatibility checks and managed runtime provisioning.
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::Cursor,
    path::{Path, PathBuf},
    process::Command,
};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaRuntime {
    pub path: String,
    pub version: String,
    pub major: u32,
    pub architecture: String,
    pub vendor: String,
    pub source: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JavaSettings { selected_path: Option<String> }

fn java_name() -> &'static str { if cfg!(windows) { "java.exe" } else { "java" } }

fn settings_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("java.json"))
}
fn load_settings(app: &AppHandle) -> JavaSettings {
    settings_file(app).ok().and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn save_settings(app: &AppHandle, settings: &JavaSettings) -> Result<(), String> {
    let path = settings_file(app)?;
    let bytes = serde_json::to_vec_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| format!("Не удалось сохранить настройки Java: {e}"))
}
fn executable_from(path: &Path) -> Option<PathBuf> {
    if path.is_file() && path.file_name().and_then(|n| n.to_str()).map(|n| n.eq_ignore_ascii_case(java_name())).unwrap_or(false) {
        return Some(path.to_path_buf());
    }
    let direct = path.join("bin").join(java_name());
    if direct.is_file() { return Some(direct); }
    let nested = path.join("jre").join("bin").join(java_name());
    if nested.is_file() { return Some(nested); }
    None
}
fn inspect(path: &Path, source: &str) -> Option<JavaRuntime> {
    let exe = executable_from(path)?;
    let output = Command::new(&exe).arg("-version").output().ok()?;
    if !output.status.success() { return None; }
    let text = format!("{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let version = text.lines().find(|l| l.contains("version")).unwrap_or(text.lines().next()?);
    let quoted = version.split('"').nth(1).unwrap_or(version).trim();
    let major = if quoted.starts_with("1.") {
        quoted.split('.').nth(1)?.parse().ok()?
    } else {
        quoted.split(|c| c == '.' || c == '-' || c == '+').next()?.parse().ok()?
    };
    let arch = Command::new(&exe).args(["-XshowSettings:properties", "-version"]).output().ok()
        .map(|o| format!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
        .and_then(|t| t.lines().find(|l| l.contains("os.arch")).map(|l| l.split('=').nth(1).unwrap_or("").trim().to_string()))
        .unwrap_or_else(|| if cfg!(target_pointer_width = "64") { "64-bit".into() } else { "32-bit".into() });
    let vendor = text.lines().find(|l| l.to_ascii_lowercase().contains("openjdk") || l.to_ascii_lowercase().contains("java(tm)"))
        .unwrap_or("Java").trim().to_string();
    Some(JavaRuntime { path: exe.to_string_lossy().to_string(), version: quoted.to_string(), major, architecture: arch, vendor, source: source.to_string() })
}
fn add_candidate(out: &mut Vec<JavaRuntime>, seen: &mut HashSet<String>, p: PathBuf, source: &str) {
    if let Some(exe) = executable_from(&p) {
        let key = exe.to_string_lossy().to_lowercase();
        if seen.insert(key) {
            if let Some(info) = inspect(&exe, source) { out.push(info); }
        }
    }
}
fn walk_dirs(root: &Path, depth: usize, out: &mut Vec<JavaRuntime>, seen: &mut HashSet<String>, source: &str) {
    if depth == 0 { return; }
    let Ok(entries) = fs::read_dir(root) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            add_candidate(out, seen, p.clone(), source);
            walk_dirs(&p, depth - 1, out, seen, source);
        }
    }
}
fn discover(app: &AppHandle) -> Vec<JavaRuntime> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    if let Some(path) = std::env::var_os("JAVA_HOME") {
        add_candidate(&mut out, &mut seen, PathBuf::from(path), "JAVA_HOME");
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for p in std::env::split_paths(&paths) { add_candidate(&mut out, &mut seen, p.join(java_name()), "PATH"); }
    }
    #[cfg(windows)] {
        let roots = [
            std::env::var_os("ProgramFiles").map(PathBuf::from).map(|p| p.join("Java")),
            std::env::var_os("ProgramFiles").map(PathBuf::from).map(|p| p.join("Eclipse Adoptium")),
            std::env::var_os("ProgramFiles").map(PathBuf::from).map(|p| p.join("Microsoft")),
            std::env::var_os("LOCALAPPDATA").map(PathBuf::from).map(|p| p.join("Programs").join("Eclipse Adoptium")),
            std::env::var_os("APPDATA").map(PathBuf::from).map(|p| p.join(".tlauncher").join("jre")),
            std::env::var_os("APPDATA").map(PathBuf::from).map(|p| p.join(".minecraft").join("runtime")),
        ];
        for root in roots.into_iter().flatten() { walk_dirs(&root, 3, &mut out, &mut seen, "Стандартный каталог"); }
        for key in ["HKLM\\SOFTWARE\\JavaSoft", "HKLM\\SOFTWARE\\Eclipse Adoptium", "HKLM\\SOFTWARE\\WOW6432Node\\JavaSoft"] {
            if let Ok(o) = Command::new("reg").args(["query", key, "/s"]).output() {
                let t = String::from_utf8_lossy(&o.stdout);
                for line in t.lines() {
                    let trimmed = line.trim();
                    if let Some((name, value)) = trimmed.split_once("REG_SZ") {
                        if name.trim().eq_ignore_ascii_case("JavaHome") || name.trim().eq_ignore_ascii_case("Path") {
                            add_candidate(&mut out, &mut seen, PathBuf::from(value.trim()), "Реестр Windows");
                        }
                    }
                }
            }
        }
    }
    if let Ok(appdata) = app.path().app_data_dir() {
        walk_dirs(&appdata.join("Genesis").join("runtimes"), 4, &mut out, &mut seen, "Genesis");
    }
    out.sort_by(|a,b| b.major.cmp(&a.major).then(a.path.cmp(&b.path)));
    out
}

fn required_major(version_id: &str) -> u32 {
    let parts: Vec<u32> = version_id
        .split('.')
        .filter_map(|part| part.parse().ok())
        .collect();

    // Minecraft 26.x uses the year-based version scheme and requires Java 25.
    if parts.first().copied().unwrap_or(0) >= 26 {
        return 25;
    }

    if parts.len() >= 2 && parts[0] == 1 {
        match parts[1] {
            0..=16 => 8,
            17 => 16,
            18..=19 => 17,
            20 if parts.get(2).copied().unwrap_or(0) < 5 => 17,
            20..=21 => 21,
            _ => 21,
        }
    } else {
        21
    }
}

pub fn resolve_java(app: &AppHandle, version_id: &str) -> Result<PathBuf, String> {
    let settings = load_settings(app);
    let required = required_major(version_id);

    // A manually selected runtime is preferred when it matches this Minecraft version.
    // If it does not match, use another discovered runtime with the required Java major.
    let selected_info = settings
        .selected_path
        .and_then(|path| inspect(Path::new(&path), "Выбрана пользователем"));

    if let Some(info) = selected_info.as_ref() {
        if info.major == required {
            return Ok(PathBuf::from(&info.path));
        }
    }

    let runtimes = discover(app);
    if let Some(runtime) = runtimes.into_iter().find(|runtime| runtime.major == required) {
        return Ok(PathBuf::from(runtime.path));
    }

    if let Some(info) = selected_info {
        return Err(format!(
            "Выбрана Java {}, но Minecraft {version_id} требует Java {}. \
             Совместимая Java не найдена. Установи Java {} в Настройки → Java.",
            info.major, required, required
        ));
    }

    Err(format!(
        "Не найдена Java {}, необходимая для Minecraft {version_id}. \
         Открой Настройки → Java и установи подходящую версию.",
        required
    ))
}

#[cfg(test)]
mod java_version_tests {
    use super::required_major;

    #[test]
    fn maps_legacy_minecraft_versions_to_java() {
        assert_eq!(required_major("1.16.5"), 8);
        assert_eq!(required_major("1.17.1"), 16);
        assert_eq!(required_major("1.18.2"), 17);
        assert_eq!(required_major("1.19.4"), 17);
        assert_eq!(required_major("1.20.4"), 17);
        assert_eq!(required_major("1.20.5"), 21);
        assert_eq!(required_major("1.21.1"), 21);
        assert_eq!(required_major("1.21.11"), 21);
    }

    #[test]
    fn maps_year_based_minecraft_versions_to_java_25() {
        assert_eq!(required_major("26.1"), 25);
        assert_eq!(required_major("26.4.1"), 25);
        assert_eq!(required_major("27.0"), 25);
    }
}

#[tauri::command]
pub async fn discover_java(app: AppHandle) -> Result<Vec<JavaRuntime>, String> {
    let mut list = discover(&app);
    if let Some(path) = load_settings(&app).selected_path {
        if let Some(item) = inspect(Path::new(&path), "Выбрана пользователем") {
            if let Some(existing) = list.iter_mut().find(|j| j.path.eq_ignore_ascii_case(&item.path)) {
                existing.source = "Выбрана пользователем".into();
            } else { list.insert(0, item); }
        }
    }
    Ok(list)
}
#[tauri::command]
pub fn set_java_path(app: AppHandle, path: String) -> Result<Option<JavaRuntime>, String> {
    let selected = if path.trim().is_empty() { None } else {
        let info = inspect(Path::new(path.trim()), "Выбрана пользователем")
            .ok_or_else(|| "Не удалось запустить указанный java.exe. Проверь путь.".to_string())?;
        Some(info.path.clone())
    };
    save_settings(&app, &JavaSettings { selected_path: selected.clone() })?;
    Ok(selected.and_then(|p| inspect(Path::new(&p), "Выбрана пользователем")))
}

#[tauri::command]
pub async fn install_java(app: AppHandle, version: u32) -> Result<JavaRuntime, String> {
    if !(8..=25).contains(&version) { return Err("Поддерживаются версии Java от 8 до 25.".into()); }
    let os = if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "mac" } else { "linux" };
    let arch = if cfg!(target_arch = "aarch64") { "aarch64" } else { "x64" };
    let url = format!("https://api.adoptium.net/v3/binary/latest/{version}/ga/{os}/{arch}/jre/hotspot/normal/eclipse");
    let response = reqwest::Client::new().get(&url).send().await.map_err(|e| format!("Не удалось подключиться к Eclipse Adoptium: {e}"))?;
    if !response.status().is_success() { return Err(format!("Eclipse Adoptium не предоставил Java {version} для этой платформы (HTTP {}).", response.status())); }
    let bytes = response.bytes().await.map_err(|e| format!("Ошибка загрузки Java: {e}"))?;
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?.join("Genesis").join("runtimes");
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let target = base.join(format!("java-{version}"));
    if target.exists() { fs::remove_dir_all(&target).map_err(|e| e.to_string())?; }
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Архив Java повреждён: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else { continue };
        let out = target.join(rel);
        if entry.is_dir() { fs::create_dir_all(&out).map_err(|e| e.to_string())?; }
        else {
            if let Some(parent) = out.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
            let mut file = File::create(&out).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut file).map_err(|e| e.to_string())?;
        }
    }
    fn find_java(dir: &Path, depth: usize) -> Option<PathBuf> {
        if depth == 0 { return None; }
        let direct = dir.join("bin").join(java_name());
        if direct.is_file() { return Some(direct); }
        for e in fs::read_dir(dir).ok()?.flatten() {
            if e.path().is_dir() { if let Some(p) = find_java(&e.path(), depth-1) { return Some(p); } }
        }
        None
    }
    let Some(exe) = find_java(&target, 5) else { return Err("Java скачана, но java.exe не найден внутри архива.".into()); };
    let runtime = inspect(&exe, "Установлена Genesis").ok_or("Установленная Java не прошла проверку запуска.")?;
    save_settings(&app, &JavaSettings { selected_path: Some(runtime.path.clone()) })?;
    Ok(runtime)
}
