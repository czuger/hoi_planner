//! Reading the Construction page and the list of states.

mod common;

use common::construction_markup::{building_row, building_table, heading, state_row, state_table};
use hoi4_planner::wiki::{parse_buildings, parse_german_states};

fn construction_page() -> String {
    heading("State buildings")
        + &building_table(&[
            building_row("Infrastructure", "6000", "5"),
            building_row("Dam", "Cannot be built manually", "1"),
        ])
        + &heading("Shared buildings")
        + &building_table(&[building_row("Civilian factory", "10800", "20")])
        + &heading("Deconstructing")
        + &building_table(&[building_row("Not a building", "1", "1")])
        + &heading("Province buildings")
        + &building_table(&[building_row(
            "Land fort",
            "500 + 500 * current level",
            "3-10",
        )])
        + &heading("Experimental facilities")
        + &building_table(&[building_row("Rocket facility", "20000", "1")])
}

#[test]
fn each_table_of_buildings_is_a_tab_of_the_screen() {
    let buildings = parse_buildings(&construction_page());
    let named: Vec<(&str, &str)> = buildings
        .iter()
        .map(|b| (b.id.as_str(), b.group.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("Infrastructure", "État"),
            ("Civilian_factory", "Industrie"),
            ("Land_fort", "Province"),
        ]
    );
    let positions: Vec<i64> = buildings.iter().map(|b| b.position).collect();
    assert_eq!(positions, [0, 1, 2]);
}

#[test]
fn a_building_keeps_its_name_cost_level_and_icon() {
    let buildings = parse_buildings(&construction_page());
    let factory = &buildings[1];
    assert_eq!(factory.name, "Civilian factory");
    assert_eq!(factory.cost, "10800");
    assert_eq!(factory.max_level, "20");
    assert_eq!(
        factory.icon,
        "https://hoi4.paradoxwikis.com/images/3/37/Civilian_factory.png"
    );
    assert_eq!(
        factory.icon_page,
        "https://hoi4.paradoxwikis.com/File:Civilian_factory.png"
    );
    assert_eq!(buildings[2].cost, "500 + 500 * current level");
}

#[test]
fn what_no_factory_can_build_is_left_out() {
    let buildings = parse_buildings(&construction_page());
    assert!(buildings.iter().all(|b| b.id != "Dam"));
    assert!(buildings.iter().all(|b| b.id != "Rocket_facility"));
    assert!(buildings.iter().all(|b| b.id != "Not_a_building"));
}

#[test]
fn a_page_with_no_table_gives_no_building() {
    assert!(parse_buildings("<p>Nothing here</p>").is_empty());
}

#[test]
fn only_the_states_germany_owns_are_kept_with_their_counts() {
    let page = state_table(&[
        state_row("4", "Upper Austria", "Austria", [5, 4, 1, 0, 1]),
        state_row("5", "Ermland-Masuren", "German Reich", [3, 4, 0, 0, 0]),
        state_row("51", "Rheinland", "German Reich", [5, 10, 3, 0, 6]),
    ]);
    let states = parse_german_states(&page);
    let ids: Vec<&str> = states.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["5", "51"]);
    let rheinland = &states[1];
    assert_eq!(rheinland.name, "Rheinland");
    assert_eq!(rheinland.category, "city");
    assert_eq!(
        (
            rheinland.infrastructure,
            rheinland.slots,
            rheinland.military,
            rheinland.dockyards,
            rheinland.civilian,
        ),
        (5, 10, 3, 0, 6)
    );
    assert_eq!(rheinland.position, 1);
}

#[test]
fn a_page_with_no_table_gives_no_state() {
    assert!(parse_german_states("<p>Nothing here</p>").is_empty());
}
