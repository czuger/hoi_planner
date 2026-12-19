//! The commands reading the saved pages into the JSON the binary compiles in.

mod common;

use std::fs;

use common::construction_markup::{
    building_row, building_table, heading as section_heading, state_row, state_table,
};
use common::designer_markup::{
    cost as designer_cost, frames, heading as designer_heading, hull_link, hull_row, marked_row,
    row as designer_row, table as designer_table, tech,
};
use common::doctrine_markup::{doctrine_cell, grand_table};
use common::event_markup::{cost, event_box, focus_trigger, listed, option};
use common::politics_markup::{
    country_leaders, default_leader, named_staff, research_section, research_tab, staff_section,
    staff_table,
};
use common::technology_markup::{heading, item_box, link_to, row, row_with_effects, wikitable};
use common::wiki_markup::{plain_row, wiki_heading};
use hoi4_planner::data_files::DataFiles;
use hoi4_planner::error::AppError;
use hoi4_planner::service::{
    ConstructionCounts, DesignerCounts, EventCounts, ResearchCounts, parse_construction,
    parse_designers, parse_doctrines, parse_events, parse_focuses, parse_politics,
    parse_technologies,
};
use serde_json::Value;
use tempfile::TempDir;

struct Workspace {
    dir: TempDir,
    files: DataFiles,
}

fn workspace() -> Workspace {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("data")).unwrap();
    let files = DataFiles::under(dir.path());
    Workspace { dir, files }
}

fn read_json(path: &std::path::Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn the_focus_page_becomes_the_json() {
    let work = workspace();
    let page = wiki_heading("Rhineland Branch") + &plain_row("A", "Alpha");
    fs::write(&work.files.wiki_page, page).unwrap();

    assert_eq!(parse_focuses(&work.files).unwrap(), 1);
    assert_eq!(read_json(&work.files.focuses_json)[0]["id"], "A");
    assert_eq!(
        read_json(&work.files.focuses_json)[0]["section"],
        "Rhineland Branch"
    );
}

#[test]
fn a_missing_page_says_so() {
    let work = workspace();
    let error = parse_focuses(&work.files).unwrap_err();
    assert!(error.to_string().contains("focuses.html"));
}

#[test]
fn a_page_with_no_focus_is_an_error() {
    let work = workspace();
    fs::write(&work.files.wiki_page, "<p>nothing</p>").unwrap();
    let error = parse_focuses(&work.files).unwrap_err();
    assert!(matches!(error, AppError::NothingParsed { .. }));
    assert!(!work.files.focuses_json.exists());
}

fn staff_page() -> String {
    staff_section(&[staff_table(
        "Generals",
        "Portrait",
        &[named_staff("Franz Halder")],
    )])
}

#[test]
fn the_politics_command_writes_both_files() {
    let work = workspace();
    let page = country_leaders(&[default_leader()]) + &staff_page();
    fs::write(&work.files.politics_page, page).unwrap();

    let counts = parse_politics(&work.files).unwrap();

    assert_eq!((counts.leaders, counts.staff), (1, 1));
    assert_eq!(read_json(&work.files.leaders_json)[0]["id"], "Adolf_Hitler");
    assert_eq!(read_json(&work.files.staff_json)[0]["section"], "Generals");
}

#[test]
fn a_missing_country_page_is_an_error() {
    let work = workspace();
    let error = parse_politics(&work.files).unwrap_err();
    assert!(error.to_string().contains("politics.html"));
}

#[test]
fn a_page_with_nothing_to_read_writes_nothing() {
    let work = workspace();
    fs::write(
        &work.files.politics_page,
        country_leaders(&[default_leader()]),
    )
    .unwrap();

    let error = parse_politics(&work.files).unwrap_err();

    assert!(matches!(error, AppError::NothingParsed { .. }));
    assert!(!work.files.staff_json.exists());
    assert!(!work.files.leaders_json.exists());
}

/// Every research page saved, the first holding `first` and the rest nothing to read, and a
/// country page starting 1936 with Construction I and a name no technology has.
fn save_research_pages(workspace: &Workspace, first: &str) {
    fs::create_dir(workspace.dir.path().join("data/technologies")).unwrap();
    for (index, page) in workspace.files.technology_pages.iter().enumerate() {
        fs::write(&page.path, if index == 0 { first } else { "" }).unwrap();
    }
    fs::write(
        &workspace.files.politics_page,
        research_section(&[research_tab(
            1936,
            &["Construction I", "Midget Submarine"],
            &[],
        )]),
    )
    .unwrap();
}

fn a_research_page() -> String {
    heading(2, "Construction")
        + &wikitable(&[
            row_with_effects(
                "Construction I",
                &["Construction_I"],
                1936,
                "–",
                &item_box("Weapons I", "0.50"),
            ),
            row("Construction II", 1937, &link_to("Construction_I")),
        ])
}

#[test]
fn the_research_pages_become_the_json() {
    let workspace = workspace();
    save_research_pages(&workspace, &a_research_page());

    assert_eq!(
        parse_technologies(&workspace.files).unwrap(),
        ResearchCounts {
            technologies: 2,
            equipment: 1,
            starting: vec![(1936, 1)],
            unknown_starting: vec!["Midget Submarine".to_string()],
        }
    );
    let json = read_json(&workspace.files.technologies_json);
    assert_eq!(json[0]["id"], "Construction_I");
    assert_eq!(json[0]["domain"], "Infanterie");
    assert_eq!(json[1]["requires"][0][0], "Construction_I");
    assert_eq!(json[0]["starting"][0], 1936);
    assert!(json[1].get("starting").is_none());
    let equipment = read_json(&workspace.files.equipment_json);
    assert_eq!(equipment[0]["id"], "Weapons_I");
    assert_eq!(equipment[0]["technology"], "Construction_I");
    assert_eq!(equipment[0]["cost"], 0.5);
}

#[test]
fn pages_with_no_technology_change_nothing() {
    let workspace = workspace();
    save_research_pages(&workspace, "<p>no table here</p>");
    let error = parse_technologies(&workspace.files).unwrap_err();
    assert!(matches!(error, AppError::NothingParsed { .. }));
    assert!(!workspace.files.technologies_json.exists());
    assert!(!workspace.files.equipment_json.exists());
}

#[test]
fn pages_that_unlock_nothing_to_produce_change_nothing() {
    let workspace = workspace();
    save_research_pages(&workspace, &wikitable(&[row("Construction I", 1936, "–")]));
    let error = parse_technologies(&workspace.files).unwrap_err();
    assert!(matches!(error, AppError::NothingParsed { .. }));
    assert!(!workspace.files.technologies_json.exists());
    assert!(!workspace.files.equipment_json.exists());
}

#[test]
fn a_country_page_with_no_starting_research_changes_nothing() {
    let workspace = workspace();
    save_research_pages(&workspace, &a_research_page());
    fs::write(&workspace.files.politics_page, "<p>no research here</p>").unwrap();
    let error = parse_technologies(&workspace.files).unwrap_err();
    assert!(matches!(error, AppError::NothingParsed { .. }));
    assert!(!workspace.files.technologies_json.exists());
}

#[test]
fn a_missing_research_page_is_an_error() {
    let workspace = workspace();
    let error = parse_technologies(&workspace.files).unwrap_err();
    assert!(matches!(error, AppError::FileRead { .. }));
}

/// Every doctrine page saved, the first holding `first` and the rest nothing to read.
fn save_doctrine_pages(workspace: &Workspace, first: &str) {
    fs::create_dir(workspace.dir.path().join("data/doctrines")).unwrap();
    for (index, page) in workspace.files.doctrine_pages.iter().enumerate() {
        fs::write(&page.path, if index == 0 { first } else { "" }).unwrap();
    }
}

#[test]
fn the_doctrine_pages_become_the_json() {
    let workspace = workspace();
    let page = heading(2, "Grand Doctrines")
        + &grand_table(&[doctrine_cell(
            "Mobile Warfare",
            &["Planning Speed: +20%"],
            "",
        )]);
    save_doctrine_pages(&workspace, &page);

    assert_eq!(parse_doctrines(&workspace.files).unwrap(), 1);
    let json = read_json(&workspace.files.doctrines_json);
    assert_eq!(json[0]["id"], "Mobile_Warfare");
    assert_eq!(json[0]["folder"], "Terre");
}

#[test]
fn doctrine_pages_with_no_doctrine_change_nothing() {
    let workspace = workspace();
    save_doctrine_pages(&workspace, "<p>nothing</p>");
    let error = parse_doctrines(&workspace.files).unwrap_err();
    assert!(matches!(error, AppError::NothingParsed { .. }));
    assert!(!workspace.files.doctrines_json.exists());
}

/// The decision page and the first event page saved, the others with nothing to read, and a
/// focus catalog holding `Anschluss`.
fn save_event_pages(workspace: &Workspace, decisions: &str, events: &str) {
    fs::create_dir(workspace.dir.path().join("data/events")).unwrap();
    for (index, page) in workspace.files.event_pages.iter().enumerate() {
        let markup = match index {
            0 => decisions,
            1 => events,
            _ => "",
        };
        fs::write(&page.path, markup).unwrap();
    }
    let focuses = vec![common::focus("Anschluss", "Anschluss", "S", 0)];
    fs::write(
        &workspace.files.focuses_json,
        serde_json::to_string(&focuses).unwrap(),
    )
    .unwrap();
}

fn an_event() -> String {
    event_box(
        Some("germany.4"),
        "Anschluss",
        &(listed("Is triggered only by", &[focus_trigger("Anschluss")]) + &option("Yes")),
    )
}

fn a_decision() -> String {
    event_box(Some("GER_norwegen"), "Norwegen", &cost(25))
}

#[test]
fn the_event_and_decision_pages_become_the_json() {
    let workspace = workspace();
    save_event_pages(&workspace, &a_decision(), &an_event());

    assert_eq!(
        parse_events(&workspace.files).unwrap(),
        EventCounts {
            events: 1,
            decisions: 1
        }
    );
    let json = read_json(&workspace.files.events_json);
    assert_eq!(json[0]["id"], "GER_norwegen");
    assert_eq!(json[0]["kind"], "decision");
    assert_eq!(json[1]["requires"], serde_json::json!([["Anschluss"]]));
    assert_eq!(json[1]["section"], "Événements allemands");
}

#[test]
fn event_pages_with_no_decision_change_nothing() {
    let workspace = workspace();
    save_event_pages(&workspace, "<p>nothing</p>", &an_event());
    let error = parse_events(&workspace.files).unwrap_err();
    assert!(matches!(error, AppError::NothingParsed { .. }));
    assert!(!workspace.files.events_json.exists());
}

#[test]
fn events_need_the_focus_catalog_first() {
    let workspace = workspace();
    save_event_pages(&workspace, &a_decision(), &an_event());
    fs::remove_file(&workspace.files.focuses_json).unwrap();
    let error = parse_events(&workspace.files).unwrap_err();
    assert!(error.to_string().contains("focuses.json"));
}

/// The Construction page and the list of states saved, each as given.
fn save_construction_pages(workspace: &Workspace, buildings: &str, states: &str) {
    fs::create_dir(workspace.dir.path().join("data/construction")).unwrap();
    fs::write(&workspace.files.construction_page, buildings).unwrap();
    fs::write(&workspace.files.states_page, states).unwrap();
}

fn a_construction_page() -> String {
    section_heading("Shared buildings")
        + &building_table(&[building_row("Civilian factory", "10800", "20")])
        + &section_heading("Deconstructing")
}

fn a_list_of_states() -> String {
    state_table(&[state_row(
        "51",
        "Rheinland",
        "German Reich",
        [5, 10, 3, 0, 6],
    )])
}

#[test]
fn the_construction_pages_become_the_json() {
    let workspace = workspace();
    save_construction_pages(&workspace, &a_construction_page(), &a_list_of_states());

    assert_eq!(
        parse_construction(&workspace.files).unwrap(),
        ConstructionCounts {
            buildings: 1,
            states: 1
        }
    );
    assert_eq!(
        read_json(&workspace.files.buildings_json)[0]["id"],
        "Civilian_factory"
    );
    assert_eq!(
        read_json(&workspace.files.states_json)[0]["name"],
        "Rheinland"
    );
}

#[test]
fn a_list_with_no_german_state_writes_neither_file() {
    let workspace = workspace();
    let states = state_table(&[state_row("4", "Upper Austria", "Austria", [5, 4, 1, 0, 1])]);
    save_construction_pages(&workspace, &a_construction_page(), &states);

    assert!(matches!(
        parse_construction(&workspace.files),
        Err(AppError::NothingParsed { .. })
    ));
    assert!(!workspace.files.buildings_json.exists());
    assert!(!workspace.files.states_json.exists());
}

fn save_designer_page(workspace: &Workspace, page: &str) {
    save_designer_pages(
        workspace,
        page,
        &an_aircraft_designer_page(),
        &a_ship_designer_page(),
    );
}

fn save_designer_pages(workspace: &Workspace, page: &str, aircraft: &str, ships: &str) {
    fs::create_dir(workspace.dir.path().join("data/designers")).unwrap();
    fs::write(&workspace.files.tank_designer_page, page).unwrap();
    fs::write(&workspace.files.aircraft_designer_page, aircraft).unwrap();
    fs::write(&workspace.files.ship_designer_page, ships).unwrap();
    fs::write(
        &workspace.files.technologies_json,
        r#"[{"id": "Radio", "name": "Radio", "icon": "", "icon_page": "", "domain": "Électronique",
             "section": "", "year": 1936, "base_days": 100, "position": 0},
            {"id": "Early_Destroyer", "name": "Early Destroyer", "icon": "", "icon_page": "",
             "domain": "Marine", "section": "", "year": 1922, "base_days": 100, "position": 1}]"#,
    )
    .unwrap();
}

fn a_tank_designer_page() -> String {
    designer_heading("Tank_Chassis")
        + &designer_table(
            &["", "Chassis", "Type", "Production Cost", "Prerequisites"],
            &[designer_row(
                "Basic Medium Tank Chassis",
                &["Medium", "3.75", "–"],
            )],
        )
        + &designer_heading("Land_Cruiser_Chassis")
        + &designer_heading("Tank_Radios")
        + &designer_table(
            &["", "Module", "Production Cost", "Prerequisites"],
            &[designer_row(
                "Basic Radio",
                &["0.5", &tech("Electronics_technology", "Radio")],
            )],
        )
        + &designer_heading("Tank_Special_Modules")
}

fn an_aircraft_designer_page() -> String {
    designer_heading("Small_Airframes")
        + &designer_table(
            &[
                "",
                "Airframe",
                "Weight",
                "Modules",
                "Production Cost",
                "Prerequisites",
            ],
            &[marked_row("Basic Small Airframe", &["4", "2/3", "5", "–"])],
        )
        + &designer_heading("Medium_Airframes")
        + &designer_heading("Fighter_Weapons")
        + &designer_table(
            &[
                "",
                "Module",
                "Eligible Frames",
                "Weight",
                "Production Cost",
                "Prerequisites",
            ],
            &[marked_row(
                "2x Light Machine Gun",
                &[
                    &frames(&["All Small", "All Medium"]),
                    "1",
                    "1",
                    &tech("Electronics_technology", "Radio"),
                ],
            )],
        )
        + &designer_heading("Close_Air_Support_Weapons")
}

fn a_ship_designer_page() -> String {
    designer_heading("Destroyer")
        + &designer_table(
            &["", "Hull", "Modules<br>(fixed / custom)", "Production Cost"],
            &[hull_row("Early Destroyer", "Early", &["6 / 2", "400"])],
        )
        + &designer_heading("Cruiser")
        + &designer_heading("Engine")
        + &designer_table(
            &[
                "",
                "Module",
                "Eligible Hulls",
                "Production Cost",
                "Prerequisites",
            ],
            &[marked_row(
                "Light Engine I",
                &[
                    &frames(&[&hull_link("Destroyer", "All Destroyer")]),
                    &designer_cost("+12.5%"),
                    &tech("Naval_technology", "Early_Destroyer"),
                ],
            )],
        )
        + &designer_heading("Armor")
}

#[test]
fn the_tank_designer_page_becomes_the_json() {
    let workspace = workspace();
    save_designer_page(&workspace, &a_tank_designer_page());

    assert_eq!(
        parse_designers(&workspace.files).unwrap(),
        DesignerCounts {
            chassis: 1,
            modules: 1,
            airframes: 1,
            air_modules: 1,
            hulls: 1,
            ship_modules: 1,
            unknown: Vec::new()
        }
    );
    let json = read_json(&workspace.files.tank_designer_json);
    assert_eq!(json["chassis"][0]["id"], "Basic_Medium_Tank_Chassis");
    assert_eq!(json["modules"][0]["requires"][0][0], "Radio");
    let json = read_json(&workspace.files.aircraft_designer_json);
    assert_eq!(json["airframes"][0]["id"], "Basic_Small_Airframe");
    assert_eq!(json["airframes"][0]["weapon_slots"], 2);
    assert_eq!(json["modules"][0]["requires"][0][0], "Radio");
    let json = read_json(&workspace.files.ship_designer_json);
    assert_eq!(json["hulls"][0]["id"], "Early_Destroyer");
    assert_eq!(json["hulls"][0]["custom_slots"], 2);
    assert_eq!(json["modules"][0]["cost_percent"], 12.5);
}

#[test]
fn a_ship_designer_page_with_no_hull_writes_no_file() {
    let workspace = workspace();
    let ships = a_ship_designer_page();
    save_designer_pages(
        &workspace,
        &a_tank_designer_page(),
        &an_aircraft_designer_page(),
        ships
            .split("<h3><span class=\"mw-headline\" id=\"Cruiser\"")
            .nth(1)
            .unwrap(),
    );

    assert!(matches!(
        parse_designers(&workspace.files),
        Err(AppError::NothingParsed { .. })
    ));
    assert!(!workspace.files.tank_designer_json.exists());
    assert!(!workspace.files.ship_designer_json.exists());
}

#[test]
fn an_aircraft_designer_page_with_no_airframe_writes_neither_file() {
    let workspace = workspace();
    let aircraft = an_aircraft_designer_page();
    save_designer_pages(
        &workspace,
        &a_tank_designer_page(),
        aircraft
            .split("<h3><span class=\"mw-headline\" id=\"Medium_Airframes\"")
            .nth(1)
            .unwrap(),
        &a_ship_designer_page(),
    );

    assert!(matches!(
        parse_designers(&workspace.files),
        Err(AppError::NothingParsed { .. })
    ));
    assert!(!workspace.files.tank_designer_json.exists());
    assert!(!workspace.files.aircraft_designer_json.exists());
}

#[test]
fn a_designer_page_with_no_module_writes_nothing() {
    let workspace = workspace();
    let page = a_tank_designer_page();
    save_designer_page(
        &workspace,
        page.split("<h3><span class=\"mw-headline\" id=\"Tank_Radios\"")
            .next()
            .unwrap(),
    );

    assert!(matches!(
        parse_designers(&workspace.files),
        Err(AppError::NothingParsed { .. })
    ));
    assert!(!workspace.files.tank_designer_json.exists());
}

#[test]
fn designers_need_the_research_catalog_first() {
    let workspace = workspace();
    fs::create_dir(workspace.dir.path().join("data/designers")).unwrap();
    fs::write(&workspace.files.tank_designer_page, a_tank_designer_page()).unwrap();

    assert!(matches!(
        parse_designers(&workspace.files),
        Err(AppError::FileRead { .. })
    ));
}
