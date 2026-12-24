
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRequest {
    /// Optional extra .minecraft directories selected by the user.
    #[serde(default)]
    pub extra_roots: Vec<PathBuf>,
    #[serde(default = "default_true")]
    pub include_standard_locations: bool,
}
fn default_true() -> bool { true }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedInstance {
    pub id: String,
    pub source_root: PathBuf,
    pub version_id: String,
    pub display_name: String,
    pub minecraft_version: String,
    pub loader: String,
    pub loader_version: Option<String>,
    pub mods_count: usize,
    pub worlds_count: usize,
    pub has_config: bool,
    pub has_resourcepacks: bool,
    pub has_shaderpacks: bool,
    pub source: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub roots_scanned: Vec<PathBuf>,
    pub instances: Vec<DetectedInstance>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOptions {
    pub detected_id: String,
    pub instance_name: String,
    #[serde(default = "default_true")]
    pub copy_mods: bool,
    #[serde(default = "default_true")]
    pub copy_config: bool,
    #[serde(default = "default_true")]
    pub copy_resourcepacks: bool,
    #[serde(default = "default_true")]
    pub copy_shaderpacks: bool,
    #[serde(default)]
    pub copy_worlds: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedInstance {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub source_root: PathBuf,
    pub version_id: String,
    pub loader: String,
    pub imported_at: String,
}
