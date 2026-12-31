//! Состояние новогоднего поздравления в базе данных.

use serde::{Deserialize, Serialize};

use crate::State;

const NEW_YEAR_STATE_KEY: &str = "new_year_2027";

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct NewYearState {
    #[serde(default)]
    pub acknowledged: bool,
    #[serde(default)]
    pub unread: bool,
    #[serde(default)]
    pub variant: Option<String>,
    #[serde(default)]
    pub triggered: bool,
}

pub async fn get_new_year_state() -> crate::Result<NewYearState> {
    let state = State::get().await?;
    let value: Option<String> =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key = ?")
            .bind(NEW_YEAR_STATE_KEY)
            .fetch_optional(&state.pool)
            .await?;
    Ok(value
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default())
}

pub async fn set_new_year_state(value: NewYearState) -> crate::Result<()> {
    let state = State::get().await?;
    let raw = serde_json::to_string(&value)?;
    sqlx::query(
        "INSERT INTO app_metadata (key, value, updated_at) VALUES (?, ?, unixepoch()) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(NEW_YEAR_STATE_KEY)
    .bind(raw)
    .execute(&state.pool)
    .await?;
    Ok(())
}
