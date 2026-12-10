//! Runtime settings: fixed, except the socket and data folder `cargo deploy` hands over.

use std::path::{Path, PathBuf};

/// The variable naming the folder of everything the app keeps (`cargo deploy`'s `<PREFIX>_DATA_DIR`).
pub const DATA_DIR_VAR: &str = "HOI4_PLANNER_DATA_DIR";
/// The variable naming the Unix socket to listen on (`cargo deploy`'s `<PREFIX>_SOCKET`).
pub const SOCKET_VAR: &str = "HOI4_PLANNER_SOCKET";

const DEFAULT_DATA_DIR: &str = "data";
const DEFAULT_BIND_ADDR: &str = "127.0.0.1:5000";
const DATABASE_FILE: &str = "plans.db";

/// Server settings.
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// The SQLite file, in `data/` or the data folder `cargo deploy` hands over; created if missing.
    pub database_path: PathBuf,
    /// TCP address to listen on when no socket is set.
    pub bind_addr: String,
    /// Unix socket to listen on instead of TCP, handed over by `cargo deploy`.
    pub socket_path: Option<PathBuf>,
}

impl AppConfig {
    /// The local defaults, with the socket and data folder `cargo deploy` sets, if any.
    pub fn from_env() -> AppConfig {
        let set = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
        let data_dir =
            set(DATA_DIR_VAR).map_or_else(|| PathBuf::from(DEFAULT_DATA_DIR), PathBuf::from);
        AppConfig {
            database_path: database_path(&data_dir),
            bind_addr: DEFAULT_BIND_ADDR.to_string(),
            socket_path: set(SOCKET_VAR).map(PathBuf::from),
        }
    }
}

/// The database file of a data folder.
pub fn database_path(data_dir: &Path) -> PathBuf {
    data_dir.join(DATABASE_FILE)
}

/// What a database is called on screen: its file's name.
pub fn database_label(database_path: &Path) -> String {
    database_path.file_name().map_or_else(
        || database_path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_database_lives_in_the_data_folder() {
        assert_eq!(
            database_path(Path::new("/srv/app/data")),
            Path::new("/srv/app/data/plans.db")
        );
        assert_eq!(database_path(Path::new("data")), Path::new("data/plans.db"));
    }

    #[test]
    fn a_database_is_labelled_by_its_file_name() {
        assert_eq!(database_label(Path::new("data/plans.db")), "plans.db");
        assert_eq!(database_label(Path::new("/srv/app/plans")), "plans");
    }
}
