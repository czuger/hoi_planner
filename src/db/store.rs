use std::path::Path;
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};

use crate::error::AppError;

/// The SQLite database, shared by every request.
///
/// SQLite has a single writer, so writes go through a pool of one connection and reads through
/// a read-only pool of their own. Once closed, every call fails as a database error.
#[derive(Clone)]
pub struct Store {
    writer: SqlitePool,
    reader: SqlitePool,
}

impl Store {
    /// Opens the database file, creating it and its folder if needed, and applies pending
    /// migrations.
    ///
    /// # Errors
    /// Fails when the folder cannot be created, the file cannot be opened or a migration fails.
    pub async fn open(path: &Path) -> Result<Store, AppError> {
        create_parent_folder(path)?;
        let writer = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options(path).create_if_missing(true))
            .await?;
        sqlx::migrate!("./migrations").run(&writer).await?;
        let reader = SqlitePoolOptions::new()
            .connect_with(options(path).read_only(true))
            .await?;
        Ok(Store { writer, reader })
    }

    /// Lets go of the database: every later call fails.
    pub async fn close(&self) {
        self.writer.close().await;
        self.reader.close().await;
    }

    /// Asks the database a trivial question, to know whether it answers.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub async fn ping(&self) -> Result<(), AppError> {
        sqlx::query("SELECT 1").execute(&self.reader).await?;
        Ok(())
    }

    /// The pool every write goes through.
    pub(crate) fn writer(&self) -> &SqlitePool {
        &self.writer
    }

    /// The read-only pool.
    pub(crate) fn reader(&self) -> &SqlitePool {
        &self.reader
    }
}

/// The connection settings both pools share.
fn options(path: &Path) -> SqliteConnectOptions {
    SqliteConnectOptions::new()
        .filename(path)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5))
}

/// SQLite creates a missing database file but not the folder holding it.
fn create_parent_folder(database_file: &Path) -> Result<(), AppError> {
    match database_file.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => {
            std::fs::create_dir_all(folder).map_err(AppError::DatabaseFolder)
        }
        _ => Ok(()),
    }
}
