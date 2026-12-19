//! Where the saved wiki pages are read from and their parsed catalogs written to.

use std::path::{Path, PathBuf};

use crate::domain::EventKind;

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
    /// The Construction page, saved by hand.
    pub construction_page: PathBuf,
    /// What civilian factories can build, parsed out of it, committed, which the binary
    /// compiles in.
    pub buildings_json: PathBuf,
    /// The list of states, saved by hand.
    pub states_page: PathBuf,
    /// The states Germany owns at the start, parsed out of it, committed, which the binary
    /// compiles in.
    pub states_json: PathBuf,
    /// The tank designer page, saved by hand.
    pub tank_designer_page: PathBuf,
    /// The chassis, modules and upgrades parsed out of it, committed, which the binary
    /// compiles in.
    pub tank_designer_json: PathBuf,
    /// The aircraft designer page, saved by hand.
    pub aircraft_designer_page: PathBuf,
    /// The airframes and modules parsed out of it, committed, which the binary compiles in.
    pub aircraft_designer_json: PathBuf,
    /// The ship designer page, saved by hand.
    pub ship_designer_page: PathBuf,
    /// The hulls and modules parsed out of it, committed, which the binary compiles in.
    pub ship_designer_json: PathBuf,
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
            construction_page: data.join("construction").join("Construction.html"),
            buildings_json: data.join("buildings.json"),
            states_page: data.join("construction").join("List_of_states.html"),
            states_json: data.join("states.json"),
            tank_designer_page: data.join("designers").join("Tank_designer.html"),
            tank_designer_json: data.join("tank_designer.json"),
            aircraft_designer_page: data.join("designers").join("Aircraft_designer.html"),
            aircraft_designer_json: data.join("aircraft_designer.json"),
            ship_designer_page: data.join("designers").join("Ship_designer.html"),
            ship_designer_json: data.join("ship_designer.json"),
        }
    }
}
