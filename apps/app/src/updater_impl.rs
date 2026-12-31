use crate::api::Result;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::http::HeaderValue;
use tauri::http::header::ACCEPT;
use tauri::{AppHandle, Manager, ResourceId, Runtime, Webview};
use tauri_plugin_http::reqwest;
use tauri_plugin_http::reqwest::ClientBuilder;
use tauri_plugin_updater::Error;
use tauri_plugin_updater::Update;
use tauri_plugin_updater::UpdaterExt;
use theseus::{
    LoadingBarType, emit_loading, init_loading, launcher_user_agent, settings,
};
use tokio::time::Instant;

#[derive(Default)]
pub struct PendingUpdateData(pub Mutex<Option<(Arc<Update>, Vec<u8>)>>);

#[derive(Default)]
pub struct AutoUpdateTrigger(tokio::sync::Notify);

/// Запускает периодическую фоновую проверку обновлений. Решение о скачивании
/// принимается по настройкам при каждом цикле; при включении настройки
/// проверка запускается сразу через `trigger_auto_update_check`.
pub fn start_auto_updater<R: Runtime>(app: AppHandle<R>) {
    app.manage(AutoUpdateTrigger::default());
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(30)).await;
        loop {
            if let Err(error) = background_auto_update(&app).await {
                tracing::warn!(
                    "Фоновое автообновление не выполнено: {error:#}"
                );
            }
            let trigger = app.state::<AutoUpdateTrigger>();
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(6 * 60 * 60)) => {}
                _ = trigger.0.notified() => {}
            }
        }
    });
}

pub fn trigger_auto_update_check<R: Runtime>(app: &AppHandle<R>) {
    if let Some(trigger) = app.try_state::<AutoUpdateTrigger>() {
        trigger.0.notify_one();
    }
}

async fn background_auto_update<R: Runtime>(
    app: &AppHandle<R>,
) -> anyhow::Result<()> {
    if std::env::var("MODRINTH_EXTERNAL_UPDATE_PROVIDER").is_ok() {
        return Ok(());
    }

    let settings = settings::get().await?;
    if !settings.modlex_background_enabled
        || !settings.modlex_background_auto_update
    {
        return Ok(());
    }

    let already_pending = {
        let pending = app.state::<PendingUpdateData>();
        let guard = pending.0.lock().unwrap();
        guard.is_some()
    };
    if already_pending {
        return Ok(());
    }

    let endpoint = endpoint_for_channel(&settings.modlex_update_channel)
        .parse()
        .map_err(|error| {
            anyhow::anyhow!("некорректный адрес сервера обновлений: {error}")
        })?;
    let updater = app.updater_builder().endpoints(vec![endpoint])?.build()?;
    let Some(update) = updater.check().await? else {
        tracing::info!("Фоновое автообновление: обновлений нет");
        return Ok(());
    };
    let version = update.version.clone();
    tracing::info!("Фоновое автообновление: найдено обновление {version}");
    let update = Arc::new(update);
    let data = update.download(|_, _| {}, || {}).await?;
    tracing::info!(
        "Фоновое автообновление: обновление {version} загружено ({} байт)",
        data.len()
    );
    let pending = app.state::<PendingUpdateData>();
    pending.0.lock().unwrap().replace((update, data));
    Ok(())
}

// ===== MODLEX: канал обновлений (stable/beta) =====
// Мэппинг канала на эндпоинт манифеста. Стабильный совпадает со значением из
// tauri-release.conf.json (используется как явный дефолт здесь, а не через
// плагин, чтобы оба канала были равноправны — ни один не "зашит" по
// умолчанию сильнее другого).
fn endpoint_for_channel(channel: &str) -> &'static str {
    match channel {
        "beta" => "https://gussiak.github.io/updates-beta.json",
        _ => "https://gussiak.github.io/updates.json",
    }
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMetadata {
    rid: ResourceId,
    current_version: String,
    version: String,
    date: Option<String>,
    body: Option<String>,
    raw_json: serde_json::Value,
}

/// Как встроенная команда `plugin:updater|check`, но с эндпоинтом манифеста,
/// который выбирается на лету по каналу (stable/beta) — а не зашит статично
/// в конфиг сборки. Это то, что даёт переключение канала в настройках без
/// пересборки приложения.
#[tauri::command]
pub async fn check_update_channel<R: Runtime>(
    webview: Webview<R>,
    channel: String,
) -> Result<Option<UpdateMetadata>> {
    // Хардкоженные, заведомо валидные URL — паника тут означала бы опечатку в
    // коде, а не проблему во время выполнения.
    let endpoint = endpoint_for_channel(&channel)
        .parse()
        .expect("hardcoded updater endpoint must be a valid URL");

    let updater = webview
        .updater_builder()
        .endpoints(vec![endpoint])?
        .build()?;
    let update = updater.check().await?;

    let Some(update) = update else {
        return Ok(None);
    };

    let formatted_date = match update.date {
        Some(date) => {
            let formatted = date
                .format(&time::format_description::well_known::Rfc3339)
                .map_err(|e| {
                    theseus::ErrorKind::OtherError(e.to_string()).as_error()
                })?;
            Some(formatted)
        }
        None => None,
    };

    Ok(Some(UpdateMetadata {
        current_version: update.current_version.clone(),
        version: update.version.clone(),
        date: formatted_date,
        body: update.body.clone(),
        raw_json: update.raw_json.clone(),
        rid: webview.resources_table().add(update),
    }))
}
// ===== END MODLEX =====

// Reimplementation of Update::download mostly, minus the actual download part
#[tauri::command]
pub async fn get_update_size<R: Runtime>(
    webview: Webview<R>,
    rid: ResourceId,
) -> Result<Option<u64>> {
    let update = webview.resources_table().get::<Update>(rid)?;

    let mut headers = update.headers.clone();
    if !headers.contains_key(ACCEPT) {
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/octet-stream"),
        );
    }

    let mut request = ClientBuilder::new().user_agent(launcher_user_agent());
    if let Some(timeout) = update.timeout {
        request = request.timeout(timeout);
    }
    if let Some(ref proxy) = update.proxy {
        let proxy = reqwest::Proxy::all(proxy.as_str())?;
        request = request.proxy(proxy);
    }
    let response = request
        .build()?
        .head(update.download_url.clone())
        .headers(headers)
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(Error::Network(format!(
            "Download request failed with status: {}",
            response.status()
        ))
        .into());
    }

    let content_length = response
        .headers()
        .get("Content-Length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok());

    Ok(content_length)
}

#[tauri::command]
pub async fn enqueue_update_for_installation<R: Runtime>(
    webview: Webview<R>,
    rid: ResourceId,
) -> Result<()> {
    let pending_data = webview.state::<PendingUpdateData>().inner();

    let update = webview.resources_table().get::<Update>(rid)?;

    let progress = init_loading(
        LoadingBarType::LauncherUpdate {
            version: update.version.clone(),
            current_version: update.current_version.clone(),
        },
        1.0,
        "Downloading update...",
    )
    .await?;

    let download_start = Instant::now();
    let update_data = update
        .download(
            |chunk_size, total_size| {
                let Some(total_size) = total_size else {
                    return;
                };
                if let Err(e) = emit_loading(
                    &progress,
                    chunk_size as f64 / total_size as f64,
                    None,
                ) {
                    tracing::error!(
                        "Failed to update download progress bar: {e}"
                    );
                }
            },
            || {},
        )
        .await?;
    let download_duration = download_start.elapsed();
    tracing::info!("Downloaded update in {download_duration:?}");

    pending_data
        .0
        .lock()
        .unwrap()
        .replace((update, update_data));

    Ok(())
}

#[tauri::command]
pub fn remove_enqueued_update<R: Runtime>(webview: Webview<R>) {
    let pending_data = webview.state::<PendingUpdateData>().inner();
    pending_data.0.lock().unwrap().take();
}
