mod app;
mod config;
mod database;
mod engines;
mod projects;

// Later phases. See plan.md.
mod automation;
mod builds;
mod maintenance;
mod monitoring;
mod plugins;

use tauri::Manager;
use tracing_subscriber::EnvFilter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let db =
                tauri::async_runtime::block_on(database::connect(&data_dir.join("library.db")))?;
            app.manage(app::AppState::new(db, data_dir));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            projects::commands::list_projects,
            projects::commands::list_scan_roots,
            projects::commands::add_scan_root,
            projects::commands::remove_scan_root,
            projects::commands::scan_projects,
            projects::commands::cancel_scan,
            projects::commands::launch_project,
            projects::commands::reveal_project,
            projects::commands::remove_project,
            projects::commands::project_facts,
            projects::commands::project_picture,
            projects::commands::template_picture,
            projects::commands::measure_project,
            projects::commands::open_solution,
            projects::commands::open_in_ide,
            projects::commands::find_copies,
            projects::commands::import_recent_projects,
            projects::commands::list_drives,
            projects::commands::list_templates,
            projects::commands::check_new_project,
            projects::commands::template_maps,
            projects::commands::create_project,
            projects::commands::cancel_create,
            projects::commands::check_save_template,
            projects::commands::save_project_as_template,
            projects::commands::delete_custom_template,
            engines::commands::list_engines,
            engines::commands::refresh_engines,
            engines::commands::add_engine,
            engines::commands::remove_engine,
            engines::commands::measure_engine,
            engines::commands::cancel_measure,
            engines::commands::reveal_engine,
            engines::commands::project_engines,
            engines::commands::launch_project_with_engine,
            engines::commands::detect_toolchain,
            engines::commands::check_compatibility,
            engines::commands::launch_engine_tool,
            projects::commands::preview_association,
            projects::commands::apply_association,
            projects::commands::list_association_backups,
            projects::commands::preview_association_restore,
            projects::commands::restore_association,
            config::commands::list_config_profiles,
            config::commands::config_overview,
            config::commands::preview_config,
            config::commands::apply_config,
            config::commands::list_config_backups,
            config::commands::preview_config_restore,
            config::commands::restore_config,
            config::commands::delete_config_backup,
        ])
        .run(tauri::generate_context!())
        .expect("error while running UEManager");
}
