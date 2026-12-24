
use serde_json::Value;
use std::path::Path;

pub fn classify(version_id: &str, json_path: &Path) -> (String, Option<String>, String) {
    let mut loader = "Vanilla".to_string();
    let mut loader_version = None;
    let mut minecraft_version = version_id.to_string();

    if let Ok(raw) = std::fs::read_to_string(json_path) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            let text = format!("{} {} {}", version_id,
                v.get("id").and_then(Value::as_str).unwrap_or(""),
                v.get("mainClass").and_then(Value::as_str).unwrap_or("")).to_lowercase();
            let libs = v.get("libraries").and_then(Value::as_array).cloned().unwrap_or_default();
            let lib_text = libs.iter().filter_map(|x| x.get("name").and_then(Value::as_str))
                .collect::<Vec<_>>().join(" ").to_lowercase();
            let all = format!("{text} {lib_text}");
            for candidate in ["neoforge", "forge", "fabric", "quilt", "optifine"] {
                if all.contains(candidate) {
                    loader = match candidate {
                        "neoforge" => "NeoForge",
                        "forge" => "Forge",
                        "fabric" => "Fabric",
                        "quilt" => "Quilt",
                        _ => "OptiFine",
                    }.to_string();
                    break;
                }
            }
            if let Some(mc) = v.get("inheritsFrom").and_then(Value::as_str) {
                minecraft_version = mc.to_string();
            } else {
                // Loader versions often follow the MC version in profile IDs.
                minecraft_version = extract_mc_version(&text).unwrap_or_else(|| version_id.to_string());
            }
            loader_version = libs.iter()
                .filter_map(|x| x.get("name").and_then(Value::as_str))
                .find(|name| name.to_lowercase().contains(&loader.to_lowercase()))
                .map(|s| s.rsplit(':').next().unwrap_or(s).to_string());
        }
    }
    (loader, loader_version, minecraft_version)
}

fn extract_mc_version(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i].is_ascii_digit() {
            let tail = &s[i..];
            let candidate: String = tail.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if candidate.matches('.').count() >= 1 && candidate.chars().last().is_some_and(|c| c.is_ascii_digit()) {
                return Some(candidate);
            }
        }
    }
    None
}
