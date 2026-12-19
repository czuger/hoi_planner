//! The tank designer page parser, on markup built for each test.

mod common;

use common::designer_markup::{cost, heading, row, table, tech, upgrade_table};
use common::technology;
use hoi4_planner::domain::{TankSlot, TechnologyCatalog};
use hoi4_planner::wiki::parse_tank_designer;

fn research() -> TechnologyCatalog {
    TechnologyCatalog::new(vec![
        technology(
            "Basic_Medium_Tank_Chassis",
            "Basic Medium Tank Chassis",
            Some(1938),
            0,
        ),
        technology("Radio", "Radio", Some(1936), 1),
        technology("Basic_Engine", "Basic Engine", Some(1938), 2),
    ])
}

fn chassis_section() -> String {
    heading("Tank_Chassis")
        + &table(
            &["", "Chassis", "Type", "Production Cost", "Prerequisites"],
            &[row(
                "Basic Medium Tank Chassis",
                &[
                    "Medium",
                    &cost("3.75"),
                    &tech("Armor_technology", "basic_medium_tank_chassis"),
                ],
            )],
        )
        + &heading("Land_Cruiser_Chassis")
        + &table(
            &["", "Chassis", "Type", "Production Cost", "Prerequisites"],
            &[row("Land Cruiser Chassis", &["Land Cruiser", "40", "–"])],
        )
}

fn engine_section() -> String {
    heading("Engine_types")
        + &table(
            &[
                "",
                "Module",
                "Production Cost",
                "Design Cost",
                "Prerequisites",
            ],
            &[
                row("Gasoline Engine", &[&cost("1"), "Default type", "–"]),
                row("Petrol-Electric Engine", &[&cost("2, +15%"), "5", "–"]),
                row(
                    "Gas Turbine",
                    &[
                        "2",
                        "5",
                        "<a href=\"/Special_project#Jet_Engine\">Jet Engine</a>",
                    ],
                ),
            ],
        )
        + &heading("Engine_upgrades")
        + &upgrade_table(
            "Engine",
            "0.1",
            &[
                ("0 - 4", "–".to_string()),
                ("5 - 9", tech("Engineering_technology", "Basic_Engine")),
            ],
        )
        + &heading("Suspension")
}

fn special_section() -> String {
    heading("Tank_Radios")
        + &table(
            &["", "Module", "Production Cost", "Prerequisites"],
            &[row(
                "Basic Radio",
                &[&cost("0.5"), &tech("Electronics_technology", "Radio")],
            )],
        )
        + &heading("Tank_Special_Modules")
        + &table(
            &["", "Module", "Production Cost", "Prerequisites"],
            &[row(
                "Makeshift Armor",
                &[
                    "0",
                    "<a href=\"/Norwegian_national_focus_tree#Rikstanken\">Norway via Rikstanken</a>",
                ],
            )],
        )
        + &heading("Tank_Unique_Special_Modules")
}

fn page() -> String {
    chassis_section() + &engine_section() + &special_section()
}

#[test]
fn a_chassis_is_read_with_its_cost_and_research_and_the_land_cruiser_is_left_out() {
    let page = parse_tank_designer(&page(), &research());
    let chassis = &page.designer.chassis;
    assert_eq!(chassis.len(), 1);
    assert_eq!(chassis[0].id, "Basic_Medium_Tank_Chassis");
    assert_eq!(chassis[0].kind, "Medium");
    assert_eq!(chassis[0].cost, 3.75);
    // Matched ignoring case, as the wiki is inconsistent.
    assert_eq!(
        chassis[0].requires,
        vec![vec!["Basic_Medium_Tank_Chassis".to_string()]]
    );
    assert!(
        chassis[0]
            .icon
            .ends_with("/images/1/11/Basic_Medium_Tank_Chassis.png")
    );
}

#[test]
fn modules_are_read_with_their_slot_cost_percent_and_default() {
    let page = parse_tank_designer(&page(), &research());
    let gasoline = page.designer.module("Gasoline_Engine").unwrap();
    assert_eq!(gasoline.slot, TankSlot::Engine);
    assert!(gasoline.default);
    assert_eq!(gasoline.cost, 1.0);
    let electric = page.designer.module("Petrol-Electric_Engine").unwrap();
    assert_eq!((electric.cost, electric.cost_percent), (2.0, 15.0));
    assert!(!electric.default);
    let radio = page.designer.module("Basic_Radio").unwrap();
    assert_eq!(radio.slot, TankSlot::Special);
    assert_eq!(radio.family, "radio");
    assert_eq!(radio.requires, vec![vec!["Radio".to_string()]]);
}

#[test]
fn a_special_project_is_kept_by_name_and_another_countrys_module_is_left_out() {
    let page = parse_tank_designer(&page(), &research());
    let turbine = page.designer.module("Gas_Turbine").unwrap();
    assert_eq!(turbine.special_project, "Jet Engine");
    assert!(turbine.requires.is_empty());
    assert!(page.designer.module("Makeshift_Armor").is_none());
    assert!(page.unknown.is_empty());
}

#[test]
fn an_upgrade_is_read_as_tiers_with_a_cost_per_level() {
    let page = parse_tank_designer(&page(), &research());
    let engine = &page.designer.upgrades[0];
    assert_eq!(engine.slot, TankSlot::Engine);
    assert_eq!(engine.cost_per_level, 0.1);
    assert_eq!(engine.tiers.len(), 2);
    assert_eq!(engine.tiers[0].up_to, 4);
    assert!(engine.tiers[0].requires.is_empty());
    assert_eq!(engine.tiers[1].up_to, 9);
    assert_eq!(
        engine.tiers[1].requires,
        vec![vec!["Basic_Engine".to_string()]]
    );
}

#[test]
fn a_prerequisite_no_technology_answers_to_is_said() {
    let markup = heading("Tank_Radios")
        + &table(
            &["", "Module", "Production Cost", "Prerequisites"],
            &[row(
                "Basic Radio",
                &["0.5", &tech("Electronics_technology", "Lost_Radio")],
            )],
        )
        + &heading("Tank_Special_Modules");
    let page = parse_tank_designer(&markup, &research());
    assert_eq!(page.unknown, vec!["Lost_Radio".to_string()]);
    assert!(
        page.designer
            .module("Basic_Radio")
            .unwrap()
            .requires
            .is_empty()
    );
}
