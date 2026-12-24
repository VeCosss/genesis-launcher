
use crate::library::models::{DetectedInstance, ImportOptions, ImportedInstance};
use std::{fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

pub fn import(options: ImportOptions, detected: DetectedInstance, library_root: PathBuf) -> Result<ImportedInstance, String> {
    if options.detected_id != detected.id {
        return Err("Идентификатор найденной установки не совпадает с запросом импорта.".into());
    }
    let version_component = Path::new(&detected.version_id);
    if detected.version_id.trim().is_empty()
        || version_component.components().count() != 1
        || !matches!(version_component.components().next(), Some(std::path::Component::Normal(_)))
    {
        return Err("Некорректный идентификатор версии Minecraft.".into());
    }
    let source_root = fs::canonicalize(&detected.source_root)
        .map_err(|e| format!("Не удалось проверить исходную папку: {e}"))?;
    let versions_root = fs::canonicalize(source_root.join("versions"))
        .map_err(|e| format!("Каталог versions не найден: {e}"))?;
    if !versions_root.starts_with(&source_root) {
        return Err("Каталог versions указывает за пределы исходной папки.".into());
    }
    let version_src = fs::canonicalize(versions_root.join(&detected.version_id))
        .map_err(|e| format!("Папка версии не найдена: {e}"))?;
    if !version_src.starts_with(&versions_root) || !version_src.is_dir() {
        return Err("Папка версии находится вне каталога versions.".into());
    }

    let name = sanitize_name(&options.instance_name);
    if name.is_empty() { return Err("Укажи название инстанса.".into()); }
    let id = format!("{}-{}", slug(&name), unique_suffix());
    let destination = library_root.join("instances").join(&id);
    if destination.exists() { return Err("Инстанс с таким идентификатором уже существует.".into()); }
    fs::create_dir_all(&destination).map_err(|e| format!("Не удалось создать инстанс: {e}"))?;

    let result = (|| {
        let version_dst = destination.join("versions").join(&detected.version_id);
        copy_dir(&version_src, &version_dst)?;

        for (enabled, folder) in [
            (options.copy_mods, "mods"),
            (options.copy_config, "config"),
            (options.copy_resourcepacks, "resourcepacks"),
            (options.copy_shaderpacks, "shaderpacks"),
            (options.copy_worlds, "saves"),
        ] {
            if enabled {
                let src = source_root.join(folder);
                let metadata = fs::symlink_metadata(&src);
                if let Ok(metadata) = metadata {
                    if metadata.file_type().is_symlink() {
                        return Err(format!("Исходная папка {folder} является символической ссылкой; импорт остановлен для безопасности."));
                    }
                    if metadata.is_dir() { copy_dir(&src, &destination.join(folder))?; }
                }
            }
        }

        // Preserve the original source path and import choices for future rescan/diagnostics.
        let imported_at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs().to_string();
        let metadata = serde_json::json!({
            "schemaVersion": 1,
            "id": id,
            "name": name,
            "source": "TLauncher/.minecraft",
            "sourceRoot": source_root,
            "versionId": detected.version_id,
            "minecraftVersion": detected.minecraft_version,
            "loader": detected.loader,
            "loaderVersion": detected.loader_version,
            "importedAtUnix": imported_at,
            "copied": {
                "mods": options.copy_mods, "config": options.copy_config,
                "resourcepacks": options.copy_resourcepacks, "shaderpacks": options.copy_shaderpacks,
                "saves": options.copy_worlds
            },
            "sharedAssetsAndLibraries": "not copied; launcher runtime integration required"
        });
        fs::write(destination.join("genesis-instance.json"), serde_json::to_vec_pretty(&metadata).map_err(|e| e.to_string())?)
            .map_err(|e| format!("Не удалось записать метаданные: {e}"))?;
        Ok(ImportedInstance {
            id: id.clone(), name: name.clone(), path: destination.clone(),
            source_root: source_root.clone(), version_id: detected.version_id.clone(),
            loader: detected.loader.clone(), imported_at,
        })
    })();

    if result.is_err() { let _ = fs::remove_dir_all(&destination); }
    if let Ok(instance) = &result {
        let mut catalog = list(library_root.clone())?;
        catalog.retain(|item| item.id != instance.id);
        catalog.push(instance.clone());
        save_catalog(&library_root, &catalog)?;
    }
    result
}

pub fn list(library_root: PathBuf) -> Result<Vec<ImportedInstance>, String> {
    let path = library_root.join("library.json");
    if !path.exists() { return Ok(Vec::new()); }
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| format!("Повреждён каталог Genesis: {e}"))
}

fn save_catalog(library_root: &Path, entries: &[ImportedInstance]) -> Result<(), String> {
    fs::create_dir_all(library_root).map_err(|e| e.to_string())?;
    let target = library_root.join("library.json");
    let temporary = library_root.join("library.json.tmp");
    let bytes = serde_json::to_vec_pretty(entries).map_err(|e| e.to_string())?;
    fs::write(&temporary, bytes).map_err(|e| e.to_string())?;
    if target.exists() { fs::remove_file(&target).map_err(|e| e.to_string())?; }
    fs::rename(&temporary, &target).map_err(|e| format!("Не удалось сохранить каталог: {e}"))
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.is_dir() { return Err(format!("Исходная папка не найдена: {}", src.display())); }
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let source = entry.path();
        let target = dst.join(entry.file_name());
        let meta = fs::symlink_metadata(&source).map_err(|e| e.to_string())?;
        if meta.file_type().is_symlink() { continue; } // Never follow symlinks outside the selected source.
        if meta.is_dir() { copy_dir(&source, &target)?; }
        else if meta.is_file() {
            if let Some(parent) = target.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
            fs::copy(&source, &target).map_err(|e| format!("Не удалось скопировать {}: {e}", source.display()))?;
        }
    }
    Ok(())
}
fn sanitize_name(value: &str) -> String {
    value.chars().filter(|c| !c.is_control() && !matches!(c, '/'|'\\'|':'|'*'|'?'|'"'|'<'|'>'|'|')).collect::<String>().trim().to_string()
}
fn slug(value: &str) -> String {
    let s = value.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else if c.is_whitespace() { '-' } else { '-' }).collect::<String>();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() { "instance".into() } else { s }
}
fn unique_suffix() -> String {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis().to_string()
}
