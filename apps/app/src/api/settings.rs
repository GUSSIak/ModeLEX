use crate::api::Result;
use tauri::Runtime;
use theseus::modlex_music::LocalMusicFile;
use theseus::prelude::*;

pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("settings")
        .invoke_handler(tauri::generate_handler![
            settings_get,
            settings_set,
            store_usage,
            store_cleanup,
            store_set_cache_limit,
            cancel_directory_change,
            modlex_list_local_music_files,
            modlex_can_write_hosts_file,
            modlex_restore_hosts_file,
            modlex_cache_global_background,
            modlex_remove_cached_global_background
        ])
        .build()
}

#[tauri::command]
pub async fn store_usage() -> Result<settings::StoreUsage> {
    Ok(settings::store_usage().await?)
}

#[tauri::command]
pub async fn store_cleanup() -> Result<u64> {
    Ok(settings::store_cleanup().await?)
}

#[tauri::command]
pub async fn store_set_cache_limit(bytes: u64) -> Result<()> {
    Ok(settings::store_set_cache_limit(bytes).await?)
}

// Get full settings
// invoke('plugin:settings|settings_get')
#[tauri::command]
pub async fn settings_get() -> Result<Settings> {
    let res = settings::get().await?;
    Ok(res)
}

// Set full settings
// invoke('plugin:settings|settings_set', settings)
#[tauri::command]
pub async fn settings_set<R: Runtime>(
    app: tauri::AppHandle<R>,
    settings: Settings,
) -> Result<()> {
    let background_settings = settings.clone();
    settings::set(settings).await?;
    let background_app = app.clone();
    let _ = app.run_on_main_thread(move || {
        crate::background::apply_settings(
            &background_app,
            &background_settings,
        );
    });
    crate::trigger_auto_update_check(&app);
    Ok(())
}

#[tauri::command]
pub async fn cancel_directory_change<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<()> {
    let identifier = &app.config().identifier;
    settings::cancel_directory_change(identifier).await?;
    Ok(())
}

#[tauri::command]
pub async fn modlex_list_local_music_files(
    folder: &str,
) -> Result<Vec<LocalMusicFile>> {
    let res = theseus::modlex_music::list_local_music_files(folder).await?;
    Ok(res)
}

#[tauri::command]
pub async fn modlex_can_write_hosts_file() -> bool {
    theseus::settings::modlex_can_write_hosts_file().await
}

#[tauri::command]
pub async fn modlex_restore_hosts_file() -> Result<bool> {
    let res = theseus::settings::modlex_restore_hosts_file().await?;
    Ok(res)
}

#[tauri::command]
pub async fn modlex_cache_global_background(
    path: std::path::PathBuf,
) -> Result<String> {
    let res = theseus::modlex_background::cache_global_background(path).await?;
    Ok(res)
}

#[tauri::command]
pub async fn modlex_remove_cached_global_background(
    cached_path: String,
) -> Result<()> {
    theseus::modlex_background::remove_cached_global_background(&cached_path)
        .await?;
    Ok(())
}
