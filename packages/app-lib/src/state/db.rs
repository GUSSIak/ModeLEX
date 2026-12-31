use crate::ErrorKind;
use crate::state::DirectoryInfo;
use sqlx::sqlite::{
    SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions,
};
use sqlx::{Pool, Sqlite};
use std::path::Path;
use std::time::Duration;

pub(crate) async fn connect(
    app_identifier: &str,
) -> crate::Result<Pool<Sqlite>> {
    let settings_dir = DirectoryInfo::initial_settings_dir_path(app_identifier)
        .ok_or(ErrorKind::FSError(
            "could not find valid config dir".to_string(),
        ))?;

    crate::util::io::create_dir_all(&settings_dir).await?;

    let db_path = settings_dir.join("app.db");

    connect_app_db(&db_path).await
}

async fn connect_app_db(db_path: &Path) -> crate::Result<Pool<Sqlite>> {
    if let Err(err) =
        super::db_backup::maybe_backup_existing_app_db(db_path).await
    {
        tracing::warn!(
            "Continuing without a pre-migration app database backup: {err}"
        );
    }
    open_migrated_app_db(db_path).await
}

async fn open_migrated_app_db(db_path: &Path) -> crate::Result<Pool<Sqlite>> {
    let pool = open_app_db_pool(db_path).await?;

    if let Err(err) = stale_data_cleanup(&pool).await {
        tracing::warn!(
            "Failed to clean up stale data from state database before migrations: {err}"
        );
    }

    // ModLEX: dev/pre-dev/release builds all share this one real app.db (same
    // `identifier`), and dev builds routinely run ahead of what's actually
    // shipped — every migration added during a session gets applied here the
    // moment `pnpm app:dev` runs, long before a real release containing it
    // exists. Without this, that leaves the CURRENTLY INSTALLED release
    // unable to start at all ("migration X was previously applied but is
    // missing in the resolved migrations") until a new release ships with
    // that same migration. `set_ignore_missing` is sqlx's own built-in
    // escape hatch for exactly this: an older binary silently skips rows in
    // `_sqlx_migrations` it doesn't recognize instead of hard-failing. This
    // is safe *because* every migration in this project is purely additive
    // (`ALTER TABLE ... ADD COLUMN ... DEFAULT ...`) and every query uses an
    // explicit column list rather than `SELECT *` — an older binary never
    // references a newer column, so its presence on disk is inert to it.
    // This does NOT silence a genuinely-changed already-known migration
    // (`VersionMismatch`) — only ones this binary has never heard of at all.
    let mut migrator = sqlx::migrate!();
    migrator.set_ignore_missing(true);
    if let Err(err) = migrator.run(&pool).await {
        // ModLEX: чек-сумма УЖЕ применённой миграции в dev может разъехаться
        // без реального изменения её смысла — файл прилетел патчем (git am
        // пишет LF как есть), а последующий checkout/reset с autocrlf
        // переписал его в CRLF. Терять дев-базу из-за переводов строк
        // глупо: сверяем чек-суммы применённых миграций и пробуем снова.
        // Release-сборки остаются строгими — там изменённая применённая
        // миграция реальная беда. В dev не_gate-имся по варианту ошибки:
        // дешевле залогировать и перечитать, чем гадать о формулировках.
        #[cfg(not(debug_assertions))]
        return Err(err.into());

        #[cfg(debug_assertions)]
        {
            tracing::warn!(
                "🔍 migrations: first run failed: {err}; reconciling applied checksums (dev-only)"
            );
            if let Err(rec_err) =
                reconcile_applied_migration_checksums(&pool, &migrator).await
            {
                tracing::error!("🔍 migrations: reconcile failed: {rec_err}");
                return Err(err.into());
            }
            match migrator.run(&pool).await {
                Ok(()) => tracing::info!(
                    "🔍 migrations: second run OK after checksum reconcile"
                ),
                Err(second) => {
                    tracing::error!(
                        "🔍 migrations: second run failed: {second}"
                    );
                    return Err(second.into());
                }
            }
        }
    }
    record_current_app_version(&pool).await?;

    if let Err(err) = stale_data_cleanup(&pool).await {
        tracing::warn!(
            "Failed to clean up stale data from state database: {err}"
        );
    }

    Ok(pool)
}

/// Dev-only: подтягивает чек-суммы применённых миграций к текущим файлам
/// (см. комментарий в open_migrated_app_db про autocrlf/git am).
async fn reconcile_applied_migration_checksums(
    pool: &Pool<Sqlite>,
    migrator: &sqlx::migrate::Migrator,
) -> crate::Result<()> {
    for migration in migrator.iter() {
        let row: Option<(bool, Vec<u8>)> = sqlx::query_as(
            "SELECT success, checksum FROM _sqlx_migrations WHERE version = ?",
        )
        .bind(migration.version)
        .fetch_optional(pool)
        .await?;

        let Some((success, db_checksum)) = row else {
            continue;
        };
        if !success {
            continue;
        }

        if db_checksum[..] != migration.checksum[..] {
            let hex = |bytes: &[u8]| {
                bytes
                    .iter()
                    .take(8)
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            };
            tracing::warn!(
                "🔍 migrations: checksum drift v{}: db {}.. embedded {}..; updating",
                migration.version,
                hex(&db_checksum),
                hex(&migration.checksum),
            );
            sqlx::query(
                "UPDATE _sqlx_migrations SET checksum = ? WHERE version = ?",
            )
            .bind(migration.checksum.to_vec())
            .bind(migration.version)
            .execute(pool)
            .await?;
        }
    }

    Ok(())
}

async fn open_app_db_pool(db_path: &Path) -> crate::Result<Pool<Sqlite>> {
    let conn_options = SqliteConnectOptions::new()
        .filename(db_path)
        .busy_timeout(Duration::from_secs(30))
        .journal_mode(SqliteJournalMode::Wal)
        .optimize_on_close(true, None)
        .create_if_missing(true);

    Ok(SqlitePoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .idle_timeout(Duration::from_secs(120))
        .connect_with(conn_options)
        .await?)
}

async fn record_current_app_version(pool: &Pool<Sqlite>) -> crate::Result<()> {
    let previous_version = sqlx::query_scalar!(
        "SELECT value FROM app_metadata WHERE key = 'app_version'"
    )
    .fetch_optional(pool)
    .await?;
    let already_used_sync_update = previous_version
        .as_deref()
        .and_then(|version| {
            let mut parts = version.split('.');
            Some((
                parts.next()?.parse::<u64>().ok()?,
                parts.next()?.parse::<u64>().ok()?,
            ))
        })
        .is_some_and(|version| version >= (0, 20));

    if env!("CARGO_PKG_VERSION").starts_with("0.20.")
        && already_used_sync_update
    {
        let mut settings = super::Settings::get(pool).await?;
        if settings.pending_update_toast_for_version.is_some() {
            settings.pending_update_toast_for_version = None;
            settings.update(pool).await?;
        }
    }

    sqlx::query!(
        "
		INSERT INTO app_metadata (key, value, updated_at)
		VALUES ('app_version', ?, unixepoch())
		ON CONFLICT(key) DO UPDATE SET
			value = excluded.value,
			updated_at = excluded.updated_at
		",
        env!("CARGO_PKG_VERSION"),
    )
    .execute(pool)
    .await?;

    Ok(())
}

/// Cleans up data from the database that is no longer referenced, but must be
/// kept around for a little while to allow users to recover from accidental
/// deletions.
async fn stale_data_cleanup(pool: &Pool<Sqlite>) -> crate::Result<()> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;

    let has_skin_tables = sqlx::query!(
		"SELECT COUNT(*) AS \"count!: i64\" FROM sqlite_master WHERE type = 'table' AND name IN ('custom_minecraft_skins', 'minecraft_users')",
	)
	.fetch_one(&mut *tx)
	.await?
	.count == 2;

    if has_skin_tables {
        sqlx::query!(
			"DELETE FROM custom_minecraft_skins WHERE minecraft_user_uuid NOT IN (SELECT uuid FROM minecraft_users)"
		)
		.execute(&mut *tx)
		.await?;
    }

    tx.commit().await?;

    Ok(())
}
