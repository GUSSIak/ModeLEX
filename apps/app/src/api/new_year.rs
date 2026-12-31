use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use chrono::{Local, NaiveDate, NaiveDateTime};
use notify_rust::Notification;
#[cfg(target_os = "windows")]
use notify_rust::NotificationResponse;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use theseus::new_year::{NewYearState, get_new_year_state, set_new_year_state};

use crate::api::Result;

const NEW_YEAR: i32 = 2027;

const NOTIFICATION_TITLE: &str = "Вульфи поздравляет вас с новым 2027 годом!";

const NOTIFICATION_BODY: &str = "А я тут сидел тихонько в фоне и считал минуты, чтобы поздравить вас первым! Ну, или хотя бы одним из первых... хехе\nНадеюсь, вы сейчас в хорошей и тёплой компании, на столе всякие вкусняхи, а за окном уже громыхают салюты! А может, вы смотрите на них, стоя на улице с друзьями? В любом случае! Желаю вам в этом году замечательных людей рядом, хорошего настроения, тепла даже в самую суровую зиму и сотни новых воспоминаний!\nУспехов и удачи в новом году!\nА если вы празднуете один... то теперь нас хотя бы двое! Спасибо, что остаётесь со мной!\nВы также можете зайти в наш дискорд-канал и посидеть в войсе с моим хозяином! А может, и не только!";

const NOTIFICATION_BODY_IN_GAME: &str = "Похоже, вы встречаете Новый год за игрой. А может, вы сейчас стоите в афк и уже пошли праздновать со всеми? Или просто время на компьютере спешит, а я всё испортил? В любом случае Вульфи поздравляет вас с наступающим 2027 годом! Надеюсь, вы встречаете этот Новый год в тёплой и хорошей компании, будь то за пк, за столом, а может, и уже на улице, смотря на салюты! Желаю вам провести этот год в кругу хороших людей, много тепла даже в суровую зиму, хорошего настроения и сотни новых воспоминаний! Желаем успехов и удачи в новом году! А если ты празднуешь один... Мне жаль.. Но нас уже хотя бы двое! Вульфи благодарен тебе, что ты всё ещё с ним! Ты можешь присоединиться к дискорд-каналу и пообщаться там с хозяином Вульфи! А может, и не только! Кто знает, сколько таких же людей, как ты?";

static SCHEDULER_STARTED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Serialize)]
struct NewYearPayload {
    in_game: bool,
    auto_open: bool,
}

/// Возвращает состояние новогоднего поздравления из базы данных.
#[tauri::command]
pub async fn new_year_get_state() -> Result<NewYearState> {
    Ok(get_new_year_state().await?)
}

/// Сохраняет состояние новогоднего поздравления в базу данных.
#[tauri::command]
pub async fn new_year_set_state(state: NewYearState) -> Result<()> {
    set_new_year_state(state).await?;
    Ok(())
}

/// Запускает фоновый планировщик новогоднего поздравления.
pub fn start_scheduler(app: AppHandle) {
    if SCHEDULER_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }

    tauri::async_runtime::spawn(async move {
        let Some(target) = midnight_target() else {
            return;
        };
        let Some(holiday_end) = holiday_end() else {
            return;
        };

        loop {
            let now = Local::now().naive_local();
            if now < target {
                wait_until(target).await;
                handle_midnight(app.clone()).await;
            } else if now < holiday_end {
                handle_midnight(app.clone()).await;
            }

            if !cfg!(debug_assertions) {
                break;
            }

            wait_until_before(target).await;
        }
    });
}

async fn wait_until_before(target: NaiveDateTime) {
    loop {
        if Local::now().naive_local() < target {
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Сообщает, запущена ли сейчас игра.
#[tauri::command]
pub async fn new_year_is_game_running() -> Result<bool> {
    Ok(is_game_running().await)
}

async fn is_game_running() -> bool {
    match theseus::process::any_running().await {
        Ok(true) => return true,
        Ok(false) => {}
        Err(error) => {
            tracing::warn!(
                "Не удалось проверить запущенную игру лаунчера: {error}"
            );
        }
    }

    tokio::task::spawn_blocking(minecraft_process_running)
        .await
        .unwrap_or(false)
}

fn minecraft_process_running() -> bool {
    let mut system = sysinfo::System::new();
    system.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing()
            .with_cmd(sysinfo::UpdateKind::OnlyIfNotSet)
            .with_exe(sysinfo::UpdateKind::OnlyIfNotSet),
    );

    system.processes().values().any(|process| {
        let name = process.name().to_string_lossy().to_lowercase();
        if name == "minecraft.windows.exe" {
            return true;
        }

        #[cfg(target_os = "windows")]
        let is_java = name == "javaw.exe" || name == "java.exe";
        #[cfg(not(target_os = "windows"))]
        let is_java = name == "java";
        if !is_java {
            return false;
        }

        let exe_marker = process
            .exe()
            .map(|path| path.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if exe_marker.contains(".minecraft")
            || exe_marker.contains("net.minecraft")
        {
            return true;
        }

        process.cmd().iter().any(|arg| {
            let arg = arg.to_string_lossy().to_lowercase();
            arg.contains(".minecraft")
                || arg.contains("net.minecraft")
                || arg.contains("net.fabricmc")
                || arg.contains("fabric-loader")
                || arg.contains("forge")
                || arg.contains("neoforge")
        })
    })
}

fn midnight_target() -> Option<NaiveDateTime> {
    NaiveDate::from_ymd_opt(NEW_YEAR, 1, 1)?.and_hms_opt(0, 0, 0)
}

fn holiday_end() -> Option<NaiveDateTime> {
    NaiveDate::from_ymd_opt(NEW_YEAR, 1, 15)?.and_hms_opt(0, 0, 0)
}

async fn wait_until(target: NaiveDateTime) {
    loop {
        let now = Local::now().naive_local();
        if now >= target {
            break;
        }
        let remaining_ms = (target - now).num_milliseconds().max(1) as u64;
        let max_sleep_ms = if cfg!(debug_assertions) {
            1_000
        } else {
            30_000
        };
        let sleep_ms = if remaining_ms > 5_000 {
            remaining_ms.min(max_sleep_ms)
        } else if remaining_ms > 1_500 {
            remaining_ms.min(250)
        } else {
            remaining_ms.min(100).max(1)
        };
        tokio::time::sleep(Duration::from_millis(sleep_ms)).await;
    }
}

fn variant_for(in_game: bool) -> &'static str {
    if in_game { "game" } else { "normal" }
}

async fn handle_midnight(app: AppHandle) {
    let Some(target) = midnight_target() else {
        return;
    };
    let Some(holiday_end) = holiday_end() else {
        return;
    };

    let now = Local::now().naive_local();
    if now < target || now >= holiday_end {
        return;
    }

    let mut state = match get_new_year_state().await {
        Ok(state) => state,
        Err(error) => {
            tracing::warn!(
                "Не удалось прочитать состояние новогоднего поздравления: {error}"
            );
            NewYearState::default()
        }
    };
    if state.triggered {
    ///    tracing::info!("Новогоднее поздравление уже было отправлено ранее");
        return;
    }

    let in_game = is_game_running().await;
    let window = app.get_webview_window("main");
    let focused = window
        .as_ref()
        .map(|window| window.is_focused().unwrap_or(false))
        .unwrap_or(false);
    let visible = window
        .as_ref()
        .map(|window| window.is_visible().unwrap_or(false))
        .unwrap_or(false);
    let auto_open = !in_game && window.is_some() && focused && visible;

    state.triggered = true;
    state.acknowledged = true;
    state.unread = !auto_open;
    state.variant = Some(variant_for(in_game).to_string());
    if let Err(error) = set_new_year_state(state).await {
        tracing::warn!(
            "Не удалось сохранить состояние новогоднего поздравления: {error}"
        );
    }

    tracing::info!(
        in_game,
        focused,
        visible,
        auto_open,
        "Новогоднее поздравление: обработка полуночи"
    );

    if auto_open {
        if let Some(window) = window.as_ref() {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    } else {
        show_notification(&app, in_game);
    }

    if app.get_webview_window("main").is_some() {
        let payload = NewYearPayload { in_game, auto_open };
        if let Err(error) = app.emit("new-year://midnight", payload) {
            tracing::warn!(
                "Не удалось отправить событие новогоднего поздравления: {error}"
            );
        }
    }
}

fn show_notification(app: &AppHandle, in_game: bool) {
    let mut notification = Notification::new();
    notification
        .summary(NOTIFICATION_TITLE)
        .body(if in_game {
            NOTIFICATION_BODY_IN_GAME
        } else {
            NOTIFICATION_BODY
        })
        .sound_name("Default")
        .timeout(notify_rust::Timeout::Milliseconds(25_000))
        .auto_icon();

    #[cfg(target_os = "windows")]
    notification.app_id(&app.config().identifier);

    #[cfg(target_os = "macos")]
    {
        let _ = notify_rust::set_application(if tauri::is_dev() {
            "com.apple.Terminal"
        } else {
            &app.config().identifier
        });
    }

    match notification.show() {
        Ok(handle) => {
            tracing::info!(in_game, "Новогоднее уведомление показано");
            #[cfg(target_os = "windows")]
            {
                let app = app.clone();
                let result = std::thread::Builder::new()
                    .name("new-year-notification".into())
                    .spawn(move || {
                        let result = handle.wait_for_response(
                            |response: &NotificationResponse| {
                                tracing::info!(
                                    ?response,
                                    "Ответ на новогоднее уведомление"
                                );
                                if matches!(
                                    response,
                                    NotificationResponse::Default
                                ) {
                                    open_greeting(&app, in_game);
                                }
                            },
                        );
                        if let Err(error) = result {
                            tracing::warn!(
                                "Ожидание ответа на новогоднее уведомление завершилось: {error}"
                            );
                        }
                    });
                if let Err(error) = result {
                    tracing::warn!(
                        "Не удалось запустить поток ожидания клика по новогоднему уведомлению: {error}"
                    );
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                let _ = (handle, app, in_game);
            }
        }
        Err(error) => {
            tracing::warn!(
                "Не удалось показать новогоднее уведомление: {error}"
            );
        }
    }
}

fn open_greeting(app: &AppHandle, in_game: bool) {
    if midnight_target()
        .is_none_or(|target| Local::now().naive_local() < target)
    {
        return;
    }

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut state = get_new_year_state().await.unwrap_or_default();
        state.triggered = true;
        state.acknowledged = true;
        state.unread = true;
        state.variant = Some(variant_for(in_game).to_string());
        if let Err(error) = set_new_year_state(state).await {
            tracing::warn!(
                "Не удалось сохранить состояние новогоднего поздравления: {error}"
            );
        }

        let window_app = app.clone();
        let _ = app.run_on_main_thread(move || {
            crate::background::open_main_window(&window_app);
        });

        if app.get_webview_window("main").is_some() {
            let payload = NewYearPayload {
                in_game,
                auto_open: true,
            };
            if let Err(error) = app.emit("new-year://open-greeting", payload) {
                tracing::warn!(
                    "Не удалось отправить событие открытия поздравления: {error}"
                );
            }
        }
    });
}
