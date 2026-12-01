fn main() {
    // `sqlx::migrate!` embeds the SQL files, so a changed migration must trigger a rebuild.
    println!("cargo:rerun-if-changed=migrations");
    tauri_build::build()
}
