//! Runtime settings: fixed, except the socket and data folder `cargo deploy` hands over.

use std::path::{Path, PathBuf};

use crate::domain::EventKind;

/// The variable naming the folder of everything the app keeps (`cargo deploy`'s `<PREFIX>_DATA_DIR`).
pub const DATA_DIR_VAR: &str = "HOI4_PLANNER_DATA_DIR";
/// The variable naming the Unix socket to listen on (`cargo deploy`'s `<PREFIX>_SOCKET`).
pub const SOCKET_VAR: &str = "HOI4_PLANNER_SOCKET";

const DEFAULT_DATA_DIR: &str = "data";
const DEFAULT_BIND_ADDR: &str = "127.0.0.1:5000";
const DATABASE_FOLDER: &str = "hoi4_planner.polodb";

/// Server settings.
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// The PoloDB folder, in `data/` or the data folder `cargo deploy` hands over; created if missing.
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

/// The database folder of a data folder.
pub fn database_path(data_dir: &Path) -> PathBuf {
    data_dir.join(DATABASE_FOLDER)
}

/// What a database is called on screen: its folder's name.
pub fn database_label(database_path: &Path) -> String {
    database_path.file_name().map_or_else(
        || database_path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// One saved page of the research tree.
#[derive(Debug, Clone)]
pub struct TechnologyPageFile {
    /// The research area it covers, as the catalog names it on screen.
    pub domain: &'static str,
    /// The file.
    pub path: PathBuf,
}

/// The saved research pages, DLC versions only, in the order the catalog lists them.
const TECHNOLOGY_PAGES: [(&str, &str); 9] = [
    ("Infanterie", "Infantry_technology.html"),
    ("Compagnies de soutien", "Support_Companies_technology.html"),
    ("Blindés", "Armor_technology.html"),
    ("Artillerie", "Artillery_technology.html"),
    ("Ingénierie", "Engineering_technology.html"),
    ("Industrie", "Industry_technology.html"),
    ("Aviation", "Air_technology.html"),
    ("Marine", "Naval_technology.html"),
    ("Soutien naval", "Naval_support_technology.html"),
];

/// One saved doctrine page.
#[derive(Debug, Clone)]
pub struct DoctrinePageFile {
    /// The folder it covers, as the catalog names it on screen.
    pub folder: &'static str,
    /// The file.
    pub path: PathBuf,
}

/// The saved doctrine pages, in the order the catalog lists them.
const DOCTRINE_PAGES: [(&str, &str); 3] = [
    ("Terre", "Land_doctrine.html"),
    ("Mer", "Naval_Doctrine.html"),
    ("Air", "Air_Doctrine.html"),
];

/// One saved page of events or decisions.
#[derive(Debug, Clone)]
pub struct EventPageFile {
    /// Events or decisions.
    pub kind: EventKind,
    /// What the catalog lists its events under.
    pub label: &'static str,
    /// The file.
    pub path: PathBuf,
}

/// The saved event and decision pages, in the order the catalog lists them.
const EVENT_PAGES: [(EventKind, &str, &str); 6] = [
    (EventKind::Decision, "Décisions", "German_decisions.html"),
    (
        EventKind::Event,
        "Événements allemands",
        "German_events.html",
    ),
    (
        EventKind::Event,
        "Waking the Tiger",
        "German_events_WtT.html",
    ),
    (EventKind::Event, "Man the Guns", "German_events_MtG.html"),
    (EventKind::Event, "Götterdämmerung", "German_events_GD.html"),
    (
        EventKind::Event,
        "Recrutement SS",
        "SS_recruitment_events.html",
    ),
];

/// The files the wiki pages are read from and their parsed catalogs are written to.
#[derive(Debug, Clone)]
pub struct DataFiles {
    /// The German national focus tree page, saved by hand.
    pub wiki_page: PathBuf,
    /// The catalog parsed out of it, committed, which the binary compiles in.
    pub focuses_json: PathBuf,
    /// The German Reich country page, saved by hand.
    pub politics_page: PathBuf,
    /// The country leaders parsed out of it.
    pub leaders_json: PathBuf,
    /// The staff and designers parsed out of it.
    pub staff_json: PathBuf,
    /// The research pages, saved by hand.
    pub technology_pages: Vec<TechnologyPageFile>,
    /// The research tree parsed out of them, committed, which the binary compiles in.
    pub technologies_json: PathBuf,
    /// What those technologies unlock for production, committed, which the binary compiles in.
    pub equipment_json: PathBuf,
    /// The land, naval and air doctrine pages, saved by hand.
    pub doctrine_pages: Vec<DoctrinePageFile>,
    /// The doctrines parsed out of them, committed, which the binary compiles in.
    pub doctrines_json: PathBuf,
    /// The German event and decision pages, saved by hand.
    pub event_pages: Vec<EventPageFile>,
    /// The events and decisions parsed out of them, committed, which the binary compiles in.
    pub events_json: PathBuf,
}

impl DataFiles {
    /// The files of the `data/` folder under `root`.
    pub fn under(root: &Path) -> DataFiles {
        let data = root.join("data");
        DataFiles {
            wiki_page: data.join("focuses.html"),
            focuses_json: data.join("focuses.json"),
            politics_page: data.join("politics.html"),
            leaders_json: data.join("politics.json"),
            staff_json: data.join("staff.json"),
            technology_pages: TECHNOLOGY_PAGES
                .iter()
                .map(|(domain, file)| TechnologyPageFile {
                    domain,
                    path: data.join("technologies").join(file),
                })
                .collect(),
            technologies_json: data.join("technologies.json"),
            equipment_json: data.join("equipment.json"),
            doctrine_pages: DOCTRINE_PAGES
                .iter()
                .map(|(folder, file)| DoctrinePageFile {
                    folder,
                    path: data.join("doctrines").join(file),
                })
                .collect(),
            doctrines_json: data.join("doctrines.json"),
            event_pages: EVENT_PAGES
                .iter()
                .map(|(kind, label, file)| EventPageFile {
                    kind: *kind,
                    label,
                    path: data.join("events").join(file),
                })
                .collect(),
            events_json: data.join("events.json"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_database_lives_in_the_data_folder() {
        assert_eq!(
            database_path(Path::new("/srv/app/data")),
            Path::new("/srv/app/data/hoi4_planner.polodb")
        );
        assert_eq!(
            database_path(Path::new("data")),
            Path::new("data/hoi4_planner.polodb")
        );
    }

    #[test]
    fn a_database_is_labelled_by_its_folder_name() {
        assert_eq!(
            database_label(Path::new("data/hoi4_planner.polodb")),
            "hoi4_planner.polodb"
        );
        assert_eq!(database_label(Path::new("/srv/app/plans")), "plans");
    }
}
