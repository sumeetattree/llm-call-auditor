use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

pub type SqlitePool = sqlx::SqlitePool;

/// Initializes an Sqlite pool.
///
/// ### TODO: Make this backend agnostic
///
/// ### Panic
/// Panics if the database could not be initialized.
pub async fn init() -> SqlitePool {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let options = SqliteConnectOptions::from_str(&database_url)
        .expect("invalid DATABASE_URL")
        .journal_mode(SqliteJournalMode::Wal)
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .connect_with(options)
        .await
        .expect("failed to connect to database");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("failed to run migrations");

    sqlx::query("PRAGMA integrity_check")
        .execute(&pool)
        .await
        .expect("integrity check failed");

    pool
}
