use crate::library::models::ImportedInstance;
use std::{fs, io, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use zip::ZipArchive;

pub fn import_zip(archive_path: PathBuf, instance_name: String, library_root: PathBuf) -> Result<ImportedInstance, String> {
    let name = instance_name.chars().filter(|c| !c.is_control() && !matches!(c, '/'|'\\'|':'|'*'|'?'|'"'|'<'|'>'|'|')).collect::<String>().trim().to_string();
    if name.is_empty() { return Err("Укажи название модпака.".into()); }
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    let id = format!("{}-{stamp}", name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric(){c}else{'-'}).collect::<String>());
    let destination = library_root.join("instances").join(&id);
    fs::create_dir_all(&destination).map_err(|e| e.to_string())?;
    let result = (|| {
        let file = fs::File::open(&archive_path).map_err(|e| e.to_string())?;
        let mut zip = ZipArchive::new(file).map_err(|e| format!("Некорректный ZIP: {e}"))?;
        let mut total: u64 = 0;
        if zip.len() > 50_000 { return Err("В ZIP слишком много файлов (лимит 50 000).".into()); }
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index).map_err(|e| e.to_string())?;
            let Some(relative) = entry.enclosed_name() else {
                continue;
            };
            if relative.as_os_str().is_empty() { continue; }
            // Skip Unix symlinks in archives; only regular files and directories are extracted.
            if entry.unix_mode().is_some_and(|mode| (mode & 0o170000) == 0o120000) { continue; }
            total = total.saturating_add(entry.size());
            if total > 8 * 1024 * 1024 * 1024 { return Err("ZIP превышает лимит распаковки 8 ГБ.".into()); }
            let output = destination.join(&relative);
            if !output.starts_with(&destination) { return Err("Обнаружен небезопасный путь в ZIP.".into()); }
            if entry.is_dir() { fs::create_dir_all(&output).map_err(|e| e.to_string())?; continue; }
            if let Some(parent) = output.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
            let mut out = fs::File::create(&output).map_err(|e| e.to_string())?;
            io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        }
        let imported_at = stamp.to_string();
        let item = ImportedInstance { id: id.clone(), name: name.clone(), path: destination.clone(), source_root: archive_path.clone(), version_id: "modpack-import".into(), loader: "Modpack".into(), imported_at };
        let metadata = serde_json::json!({"schemaVersion":1,"id":id,"name":name,"source":"zip-modpack","archive":archive_path,"importedAtUnix":stamp,"safeExtraction":true});
        fs::write(destination.join("genesis-instance.json"), serde_json::to_vec_pretty(&metadata).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        Ok(item)
    })();
    if result.is_err() { let _ = fs::remove_dir_all(&destination); }
    result
}
