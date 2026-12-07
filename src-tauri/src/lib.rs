mod app;
mod database;
mod engines;
mod projects;

// Later phases. See plan.md.
mod automation;
mod builds;
mod config;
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
            projects::commands::list_templates,
            projects::commands::check_new_project,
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running UEManager");
}
