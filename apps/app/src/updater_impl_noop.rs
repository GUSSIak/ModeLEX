use crate::api::Result;
use anyhow::anyhow;

#[derive(Default)]
pub struct PendingUpdateData(());

pub fn start_auto_updater<R: tauri::Runtime>(_app: tauri::AppHandle<R>) {}

pub fn trigger_auto_update_check<R: tauri::Runtime>(
    _app: &tauri::AppHandle<R>,
) {
}

#[tauri::command]
pub fn get_update_size() -> Result<()> {
    updates_are_disabled()
}

#[tauri::command]
pub fn enqueue_update_for_installation() -> Result<()> {
    updates_are_disabled()
}

fn updates_are_disabled() -> Result<()> {
    Err(anyhow!("updates are disabled in this build").into())
}

#[tauri::command]
pub fn remove_enqueued_update() {}

#[tauri::command]
pub fn check_update_channel(_channel: String) -> Result<()> {
    updates_are_disabled()
}
