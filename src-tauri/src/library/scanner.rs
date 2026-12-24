
use crate::library::{detector, models::{DetectedInstance, ScanReport, ScanRequest}};
use std::{collections::HashSet, fs, path::{Path, PathBuf}};

pub fn scan(request: ScanRequest) -> Result<ScanReport, String> {
    let mut roots = Vec::<PathBuf>::new();
    if request.include_standard_locations {
        roots.extend(standard_roots());
    }
    roots.extend(request.extra_roots);
    let mut unique = HashSet::new();
    roots.retain(|p| p.is_dir() && unique.insert(normalize(p)));
    let mut report = ScanReport { roots_scanned: Vec::new(), instances: Vec::new(), warnings: Vec::new() };

    for root in roots {
        report.roots_scanned.push(root.clone());
        let versions = root.join("versions");
        let entries = match fs::read_dir(&versions) {
            Ok(v) => v,
            Err(e) => { report.warnings.push(format!("{}: не удалось прочитать versions: {e}", root.display())); continue; }
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() { continue; }
            let id = entry.file_name().to_string_lossy().to_string();
            let json = dir.join(format!("{id}.json"));
            if !json.is_file() {
                // Ignore folders without a matching version descriptor.
                continue;
            }
            let (loader, loader_version, minecraft_version) = detector::classify(&id, &json);
            let mods_count = count_files(&root.join("mods"), &["jar"]);
            let worlds_count = count_dirs(&root.join("saves"));
            let mut warnings = Vec::new();
            if !root.join("assets").exists() { warnings.push("Папка assets не найдена; запуск может потребовать загрузки ресурсов.".into()); }
            if !root.join("libraries").exists() { warnings.push("Папка libraries не найдена; зависимости могут потребовать загрузки.".into()); }
            report.instances.push(DetectedInstance {
                id: format!("{}::{}", normalize(&root), id),
                source_root: root.clone(),
                version_id: id.clone(),
                display_name: format!("{loader} {minecraft_version}"),
                minecraft_version,
                loader,
                loader_version,
                mods_count,
                worlds_count,
                has_config: root.join("config").is_dir(),
                has_resourcepacks: root.join("resourcepacks").is_dir(),
                has_shaderpacks: root.join("shaderpacks").is_dir(),
                source: ".minecraft".into(),
                warnings,
            });
        }
    }
    report.instances.sort_by(|a,b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
    Ok(report)
}

pub fn standard_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(appdata) = std::env::var_os("APPDATA") { roots.push(PathBuf::from(appdata).join(".minecraft")); }
    if let Some(home) = std::env::var_os("HOME") { roots.push(PathBuf::from(home).join(".minecraft")); }
    if let Some(userprofile) = std::env::var_os("USERPROFILE") { roots.push(PathBuf::from(userprofile).join("AppData/Roaming/.minecraft")); }
    roots
}
fn count_files(path: &Path, extensions: &[&str]) -> usize {
    fs::read_dir(path).map(|it| it.flatten().filter(|e| e.path().is_file() &&
        e.path().extension().and_then(|x| x.to_str()).is_some_and(|x| extensions.contains(&x.to_lowercase().as_str()))).count()).unwrap_or(0)
}
fn count_dirs(path: &Path) -> usize {
    fs::read_dir(path).map(|it| it.flatten().filter(|e| e.path().is_dir()).count()).unwrap_or(0)
}
fn normalize(path: &Path) -> String {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()).to_string_lossy().to_lowercase()
}
