mod commands;
mod core;
mod accounts;
mod builds;
mod database;
mod diagnostics;
mod downloads;
mod java;
mod launcher;
mod library;
mod minecraft;
mod multiplayer_fix;
mod platform;
mod profiles;
mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::versions::get_version_manifest, launcher::engine::launch_game, launcher::engine::cancel_game_launch, launcher::engine::get_console_log, launcher::engine::get_current_game_log, launcher::engine::get_last_game_exit, launcher::engine::diagnose_game_log, java::discover_java, java::set_java_path, java::install_java, library::commands::scan_minecraft_locations, library::commands::import_minecraft_instance, library::commands::get_library_instances, accounts::commands::lookup_player_profile, diagnostics::telemetry::get_game_telemetry, multiplayer_fix::get_multiplayer_fix_status, multiplayer_fix::pick_authlib_file, multiplayer_fix::apply_authlib_fix, multiplayer_fix::rollback_multiplayer_fixes, multiplayer_fix::diagnose_multiplayer_fix])
        .run(tauri::generate_context!())
        .expect("error while running Project Genesis");
}
