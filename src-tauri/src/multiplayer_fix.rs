use serde::Serialize;
use sha1::{Digest, Sha1};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};
use tauri::{AppHandle, Manager};
use zip::ZipArchive;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiplayerFixStatus {
    minecraft_root: String,
    authlib_path: String,
    authlib_exists: bool,
    authlib_sha1: Option<String>,
    backup_path: String,
    backup_exists: bool,
    backup_sha1: Option<String>,
    replacement_applied: bool,
    mods_path: String,
    installed_mods: Vec<String>,
    diagnostics: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthlibFixResult {
    message: String,
    target_path: String,
    backup_path: String,
    original_sha1: String,
    replacement_sha1: String,
}

#[derive(Debug, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthlibState {
    target_path: String,
    backup_path: String,
    original_sha1: String,
    replacement_sha1: String,
    status: String,
}

fn minecraft_root() -> Result<PathBuf, String> {
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var_os("APPDATA").ok_or("Не найдена переменная APPDATA")?;
        return Ok(PathBuf::from(appdata).join(".minecraft"));
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").ok_or("Не найдена переменная HOME")?;
        return Ok(PathBuf::from(home).join("Library/Application Support/minecraft"));
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let home = std::env::var_os("HOME").ok_or("Не найдена переменная HOME")?;
        return Ok(PathBuf::from(home).join(".minecraft"));
    }
}

fn authlib_paths() -> Result<(PathBuf, PathBuf), String> {
    let target = minecraft_root()?.join("libraries/com/mojang/authlib/2.1.28/authlib-2.1.28.jar");
    let backup = target.with_file_name("authlib-2.1.28.jar.genesis-backup");
    Ok((target, backup))
}

fn state_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?
        .join("Genesis/multiplayer-fix/authlib-state.json"))
}

fn sha1_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Не удалось открыть {}: {e}", path.display()))?;
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 { break; }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn validate_authlib_archive(path: &Path) -> Result<(), String> {
    const MAX_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;
    const MAX_EXPANDED_BYTES: u64 = 128 * 1024 * 1024;
    let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
    if metadata.len() > MAX_ARCHIVE_BYTES { return Err("Файл Authlib превышает безопасный лимит 64 МБ.".into()); }
    let file = File::open(path).map_err(|e| format!("Не удалось открыть выбранный файл: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Файл не является корректным JAR/ZIP-архивом: {e}"))?;
    let mut has_authlib_package = false;
    let mut expanded_bytes = 0u64;
    let mut sink = std::io::sink();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| format!("Повреждённая запись архива: {e}"))?;
        let name = entry.name().replace('\\', "/");
        if name.starts_with("com/mojang/authlib/") { has_authlib_package = true; }
        expanded_bytes = expanded_bytes.saturating_add(std::io::copy(&mut entry, &mut sink).map_err(|e| format!("Ошибка CRC/чтения архива: {e}"))?);
        if expanded_bytes > MAX_EXPANDED_BYTES { return Err("Содержимое Authlib превышает безопасный лимит 128 МБ.".into()); }
    }
    if !has_authlib_package {
        return Err("В архиве не найдены классы com/mojang/authlib. Выбери именно исправленную authlib-библиотеку, а не произвольный ZIP.".into());
    }
    Ok(())
}

fn read_state(path: &Path) -> Option<AuthlibState> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_state(path: &Path, state: &AuthlibState) -> Result<(), String> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    let bytes = serde_json::to_vec_pretty(state).map_err(|e| e.to_string())?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, bytes).map_err(|e| e.to_string())?;
    if path.exists() { fs::remove_file(path).map_err(|e| e.to_string())?; }
    fs::rename(temp, path).map_err(|e| e.to_string())
}

fn replace_file(temp: &Path, target: &Path) -> Result<(), String> {
    if target.exists() { fs::remove_file(target).map_err(|e| format!("Не удалось заменить {} (возможно, Minecraft запущен): {e}", target.display()))?; }
    fs::rename(temp, target).map_err(|e| e.to_string())
}


#[tauri::command]
pub fn pick_authlib_file() -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        let script = r#"Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Title = 'Выбрать исправленную authlib'; $d.Filter = 'Authlib files (*.jar;*.zip)|*.jar;*.zip|All files (*.*)|*.*'; $d.Multiselect = $false; [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false); if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { [Console]::WriteLine($d.FileName) }"#;
        let mut command = Command::new("powershell.exe");
        command.args(["-NoProfile", "-STA", "-WindowStyle", "Hidden", "-Command", script]);
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; command.creation_flags(0x08000000); }
        let output = command.output().map_err(|e| format!("Не удалось открыть диалог выбора файла: {e}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }
        let selected = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Ok(if selected.is_empty() { None } else { Some(selected) });
    }
    #[cfg(not(windows))]
    { Err("Автоматический диалог выбора файла сейчас доступен только в Windows. Введи полный путь вручную.".into()) }
}

#[tauri::command]
pub fn get_multiplayer_fix_status(app: AppHandle) -> Result<MultiplayerFixStatus, String> {
    let root = minecraft_root()?;
    let (target, backup) = authlib_paths()?;
    let state_file = state_path(&app)?;
    let state = read_state(&state_file);
    let authlib_exists = target.is_file();
    let backup_exists = backup.is_file();
    let authlib_sha1 = if authlib_exists { sha1_file(&target).ok() } else { None };
    let backup_sha1 = if backup_exists { sha1_file(&backup).ok() } else { None };
    let replacement_applied = state.as_ref().map(|s| s.status == "applied" && authlib_sha1.as_deref() == Some(s.replacement_sha1.as_str())).unwrap_or(false);
    let mods = root.join("mods");
    let mut installed_mods = Vec::new();
    if let Ok(entries) = fs::read_dir(&mods) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".jar") && ["multiofflinefix", "offline-multiplayer", "forceaccessserver", "multiplayerfix"].iter().any(|needle| lower.contains(needle)) {
                installed_mods.push(name);
            }
        }
    }
    installed_mods.sort();
    let mut diagnostics = Vec::new();
    if !authlib_exists { diagnostics.push("Authlib 2.1.28 не найдена. Сначала установи/запусти Minecraft 1.16.5 хотя бы один раз.".into()); }
    else if validate_authlib_archive(&target).is_err() { diagnostics.push("Текущий authlib JAR повреждён или имеет неожиданный формат.".into()); }
    else { diagnostics.push("Текущий authlib JAR читается и имеет корректную структуру ZIP.".into()); }
    if replacement_applied { diagnostics.push("Исправленная библиотека установлена Genesis; SHA-1 совпадает с записью установки.".into()); }
    else if state.as_ref().map(|s| s.status == "applied").unwrap_or(false) { diagnostics.push("Внимание: текущая Authlib не совпадает с SHA-1 установленного Genesis исправления. Автоматический откат будет заблокирован до проверки файла.".into()); }
    if backup_exists {
        diagnostics.push(format!("Резервная копия оригинала найдена: {}", backup.display()));
        if let Some(saved) = state.as_ref() {
            if backup_sha1.as_deref() != Some(saved.original_sha1.as_str()) { diagnostics.push("ОШИБКА: SHA-1 резервной копии не совпадает с сохранённой исходной суммой.".into()); }
        }
    }
    if !installed_mods.is_empty() { diagnostics.push(format!("В .minecraft\\mods найдены потенциально подходящие моды: {}", installed_mods.join(", "))); }
    else { diagnostics.push("В .minecraft\\mods не найдены известные Multiplayer Fix-моды (это не проверяет содержимое каждого JAR).".into()); }
    Ok(MultiplayerFixStatus {
        minecraft_root: root.to_string_lossy().to_string(), authlib_path: target.to_string_lossy().to_string(),
        authlib_exists, authlib_sha1, backup_path: backup.to_string_lossy().to_string(), backup_exists,
        backup_sha1, replacement_applied, mods_path: mods.to_string_lossy().to_string(), installed_mods, diagnostics,
    })
}

#[tauri::command]
pub fn apply_authlib_fix(app: AppHandle, source_path: String) -> Result<AuthlibFixResult, String> {
    crate::launcher::engine::ensure_game_stopped_for_library_change()?;
    let source = PathBuf::from(source_path.trim().trim_matches('"'));
    if !source.is_file() { return Err("Указанный файл не найден. Введи полный путь к исправленному JAR/ZIP.".into()); }
    let extension = source.extension().and_then(|v| v.to_str()).unwrap_or("").to_ascii_lowercase();
    if extension != "jar" && extension != "zip" { return Err("Поддерживаются только файлы .jar и .zip.".into()); }
    validate_authlib_archive(&source)?;
    let (target, backup) = authlib_paths()?;
    if !target.is_file() { return Err(format!("Оригинальная библиотека не найдена: {}. Установи Minecraft 1.16.5 и повтори.", target.display())); }
    validate_authlib_archive(&target).map_err(|e| format!("Оригинальная Authlib не прошла проверку; замена отменена: {e}"))?;
    if source.canonicalize().ok() == target.canonicalize().ok() { return Err("Исходный файл совпадает с целевой библиотекой.".into()); }
    let state_file = state_path(&app)?;
    let existing_state = read_state(&state_file);
    let original_sha1 = if backup.is_file() {
        let known = existing_state.as_ref().map(|s| s.original_sha1.clone()).or_else(|| sha1_file(&backup).ok());
        let expected = known.ok_or("Не удалось проверить существующую резервную копию")?;
        if sha1_file(&backup)? != expected { return Err("Резервная копия не прошла проверку SHA-1. Автоматическая замена остановлена.".into()); }
        validate_authlib_archive(&backup).map_err(|e| format!("Резервная копия повреждена: {e}"))?;
        expected
    } else {
        let hash = sha1_file(&target)?;
        fs::copy(&target, &backup).map_err(|e| format!("Не удалось создать резервную копию: {e}"))?;
        if sha1_file(&backup)? != hash { let _ = fs::remove_file(&backup); return Err("Проверка резервной копии не прошла. Оригинал не изменён.".into()); }
        hash
    };
    let replacement_sha1 = sha1_file(&source)?;
    let temp = target.with_extension("jar.genesis-new");
    fs::copy(&source, &temp).map_err(|e| format!("Не удалось подготовить исправленную библиотеку: {e}"))?;
    validate_authlib_archive(&temp)?;
    if sha1_file(&temp)? != replacement_sha1 { let _ = fs::remove_file(&temp); return Err("Контрольная сумма подготовленной библиотеки не совпала.".into()); }
    if let Err(error) = replace_file(&temp, &target) {
        let _ = fs::remove_file(&temp);
        if backup.exists() { let restore_temp = target.with_extension("jar.genesis-restore"); let _ = fs::copy(&backup, &restore_temp); let _ = replace_file(&restore_temp, &target); }
        return Err(format!("Не удалось применить исправление: {error}"));
    }
    let state = AuthlibState { target_path: target.to_string_lossy().to_string(), backup_path: backup.to_string_lossy().to_string(), original_sha1: original_sha1.clone(), replacement_sha1: replacement_sha1.clone(), status: "applied".into() };
    if let Err(error) = write_state(&state_file, &state) {
        let restore_temp = target.with_extension("jar.genesis-restore");
        let _ = fs::copy(&backup, &restore_temp);
        let _ = replace_file(&restore_temp, &target);
        return Err(format!("Не удалось записать сведения об исправлении; оригинал восстановлен: {error}"));
    }
    Ok(AuthlibFixResult { message: "Исправленная authlib установлена. Оригинал сохранён и проверен по SHA-1.".into(), target_path: target.to_string_lossy().to_string(), backup_path: backup.to_string_lossy().to_string(), original_sha1, replacement_sha1 })
}

#[tauri::command]
pub fn rollback_multiplayer_fixes(app: AppHandle) -> Result<String, String> {
    crate::launcher::engine::ensure_game_stopped_for_library_change()?;
    let (target, backup) = authlib_paths()?;
    if !backup.is_file() { return Ok("Резервной копии authlib нет — библиотека Genesis не заменялась. Пользовательские моды не изменялись.".into()); }
    let state_file = state_path(&app)?;
    let state = read_state(&state_file);
    if let Some(state) = state.as_ref() {
        if state.status == "applied" && target.is_file() {
            let current = sha1_file(&target)?;
            if current != state.replacement_sha1 {
                return Err("Текущий authlib отличается от установленного Genesis исправления. Для безопасности откат остановлен: сначала проверь файл вручную.".into());
            }
        }
    }
    let backup_hash = sha1_file(&backup)?;
    validate_authlib_archive(&backup)?;
    let temp = target.with_extension("jar.genesis-restore");
    fs::copy(&backup, &temp).map_err(|e| e.to_string())?;
    if sha1_file(&temp)? != backup_hash { let _ = fs::remove_file(&temp); return Err("Копия для восстановления не прошла SHA-1 проверку.".into()); }
    replace_file(&temp, &target)?;
    if sha1_file(&target)? != backup_hash { return Err("После восстановления SHA-1 не совпал. Резервная копия сохранена.".into()); }
    if let Some(mut state) = state {
        state.status = "restored".into();
        write_state(&state_file, &state)?;
    }
    Ok(format!("Оригинальный authlib восстановлен. SHA-1: {backup_hash}. Резервная копия оставлена: {}", backup.display()))
}

#[tauri::command]
pub fn diagnose_multiplayer_fix(app: AppHandle) -> Result<Vec<String>, String> {
    let status = get_multiplayer_fix_status(app)?;
    let mut report = vec![format!("Игровая папка: {}", status.minecraft_root), format!("Целевой authlib: {}", status.authlib_path), format!("Authlib найден: {}", if status.authlib_exists { "да" } else { "нет" }), format!("SHA-1 текущего authlib: {}", status.authlib_sha1.as_deref().unwrap_or("недоступен")), format!("Резервная копия: {}", if status.backup_exists { "есть" } else { "нет" }), format!("SHA-1 резервной копии: {}", status.backup_sha1.as_deref().unwrap_or("недоступен")), format!("Исправление активно: {}", if status.replacement_applied { "да" } else { "нет/не подтверждено" }), format!("Папка модов: {}", status.mods_path)];
    report.extend(status.diagnostics);
    report.push("Проверка не подтверждает права аккаунта Microsoft/Xbox и не меняет настройки приватности.".into());
    Ok(report)
}
