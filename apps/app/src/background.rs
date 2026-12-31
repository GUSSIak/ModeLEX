use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::anyhow;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{
    MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
};
use tauri::{AppHandle, Manager, Runtime, WebviewWindowBuilder};
use tauri_plugin_window_state::AppHandleExt;
use theseus::prelude::*;

const TRAY_ID: &str = "modlex-tray";
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const AUTOSTART_VALUE_NAME: &str = "ModLEXApp";

/// Состояние фонового режима текущего процесса.
pub struct BackgroundState {
    background_enabled: AtomicBool,
    explicit_exit: AtomicBool,
}

impl Default for BackgroundState {
    fn default() -> Self {
        Self {
            background_enabled: AtomicBool::new(true),
            explicit_exit: AtomicBool::new(false),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StartupConfig {
    /// Запуск с флагом `--background` и включённым фоновым режимом.
    pub background_mode: bool,
}

pub fn is_background_enabled<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<BackgroundState>()
        .map(|state| state.background_enabled.load(Ordering::SeqCst))
        .unwrap_or(false)
}

pub fn is_explicit_exit<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<BackgroundState>()
        .is_some_and(|state| state.explicit_exit.load(Ordering::SeqCst))
}

pub fn mark_explicit_exit<R: Runtime>(app: &AppHandle<R>) {
    if let Some(state) = app.try_state::<BackgroundState>() {
        state.explicit_exit.store(true, Ordering::SeqCst);
    }
}

/// Создаёт главное окно из конфигурации. Tauri не создаёт окна автоматически,
/// потому что в `tauri.conf.json` у окна `main` стоит `"create": false`.
pub fn create_main_window<R: Runtime>(
    app: &AppHandle<R>,
) -> anyhow::Result<tauri::WebviewWindow<R>> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .ok_or_else(|| anyhow!("в конфигурации не найдено окно main"))?;
    let window = WebviewWindowBuilder::from_config(app, config)?.build()?;
    #[cfg(not(target_os = "linux"))]
    if let Err(error) = window.set_shadow(true) {
        tracing::warn!("Failed to set window shadow: {error}");
    }
    Ok(window)
}

/// Показывает существующее главное окно или создаёт его заново.
pub fn open_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    match create_main_window(app) {
        Ok(_) => tracing::info!("Главное окно создано"),
        Err(error) => {
            tracing::error!("Не удалось создать главное окно: {error}")
        }
    }
}

/// Закрытие окна сворачивает приложение в трей, если фоновый режим включён.
/// Окно и WebView уничтожаются, чтобы не держать память в фоне; при следующем
/// открытии окно создаётся заново из конфигурации.
pub fn handle_window_event<R: Runtime>(
    window: &tauri::Window<R>,
    event: &tauri::WindowEvent,
) {
    if window.label() != "main" {
        return;
    }

    let tauri::WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };

    let app = window.app_handle();
    if !is_background_enabled(app) || is_explicit_exit(app) {
        return;
    }

    api.prevent_close();
    let _ = window.hide();
    if let Err(error) = app.save_window_state(
        tauri_plugin_window_state::StateFlags::POSITION
            | tauri_plugin_window_state::StateFlags::SIZE
            | tauri_plugin_window_state::StateFlags::MAXIMIZED,
    ) {
        tracing::warn!("Не удалось сохранить состояние окна: {error}");
    }
    if let Err(error) = window.destroy() {
        tracing::warn!(
            "Не удалось уничтожить окно при сворачивании в трей: {error}"
        );
    }
}

fn ensure_tray<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    if app.tray_by_id(TRAY_ID).is_some() {
        return Ok(());
    }

    let open_item =
        MenuItem::with_id(app, "open", "Открыть", true, None::<&str>)?;
    let quit_item =
        MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_item, &quit_item])?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("ModLEX App")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => open_main_window(app),
            "quit" => {
                mark_explicit_exit(app);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                open_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

pub fn sync_tray<R: Runtime>(app: &AppHandle<R>, enabled: bool) {
    if enabled {
        if let Err(error) = ensure_tray(app) {
            tracing::warn!("Не удалось создать иконку в трее: {error}");
        }
    } else if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_visible(false);
        app.remove_tray_by_id(TRAY_ID);
    }
}

#[cfg(target_os = "windows")]
pub fn sync_autostart(enabled: bool) {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE};

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let result = (|| -> std::io::Result<()> {
        let key = hkcu
            .open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE | KEY_QUERY_VALUE)?;
        if enabled {
            let exe = std::env::current_exe()?;
            let command = format!("\"{}\" --background", exe.display());
            key.set_value(AUTOSTART_VALUE_NAME, &command)
        } else {
            match key.delete_value(AUTOSTART_VALUE_NAME) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    Ok(())
                }
                Err(error) => Err(error),
            }
        }
    })();

    match result {
        Ok(()) => tracing::info!(enabled, "Автозапуск синхронизирован"),
        Err(error) => {
            tracing::warn!("Не удалось обновить автозапуск: {error}")
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn sync_autostart(_enabled: bool) {}

pub fn apply_settings<R: Runtime>(app: &AppHandle<R>, settings: &Settings) {
    let background_enabled = settings.modlex_background_enabled;
    if let Some(state) = app.try_state::<BackgroundState>() {
        state
            .background_enabled
            .store(background_enabled, Ordering::SeqCst);
    }
    sync_tray(app, background_enabled);
    sync_autostart(background_enabled && settings.modlex_autostart_enabled);
}

/// Поднимает лёгкое состояние, читает настройки и применяет трей/автозапуск.
pub fn startup<R: Runtime>(
    app: &AppHandle<R>,
    background_arg: bool,
) -> StartupConfig {
    app.manage(BackgroundState::default());

    let identifier = app.config().identifier.clone();
    let version = app.package_info().version.to_string();

    let settings = tauri::async_runtime::block_on(async move {
        if let Err(error) = State::init_background(identifier, version).await {
            tracing::warn!(
                "Не удалось выполнить фоновую инициализацию состояния: {error:#}"
            );
        }
        settings::get().await
    });

    match settings {
        Ok(settings) => {
            apply_settings(app, &settings);
            StartupConfig {
                background_mode: background_arg
                    && settings.modlex_background_enabled,
            }
        }
        Err(error) => {
            tracing::warn!(
                "Не удалось прочитать настройки при запуске: {error:#}"
            );
            let state = app.state::<BackgroundState>();
            state.background_enabled.store(true, Ordering::SeqCst);
            sync_tray(app, true);
            sync_autostart(true);
            StartupConfig {
                background_mode: background_arg,
            }
        }
    }
}
