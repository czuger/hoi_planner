//! The tank, aircraft and ship designer page parsers, on markup built for each test.

mod common;

use common::designer_markup::{
    cost, frames, heading, hull_link, hull_row, marked_row, row, table, tech, upgrade_table,
};
use common::technology;
use hoi4_planner::domain::{AirSlot, TankSlot, TechnologyCatalog};
use hoi4_planner::wiki::{parse_aircraft_designer, parse_ship_designer, parse_tank_designer};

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
fn a_module_whose_only_technology_is_unknown_is_left_out_and_said() {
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
    assert!(page.designer.module("Basic_Radio").is_none());
}

fn air_research() -> TechnologyCatalog {
    TechnologyCatalog::new(vec![
        technology(
            "Basic_Small_Airframe",
            "Basic Small Airframe",
            Some(1936),
            0,
        ),
        technology("Engines_I", "Engines I", Some(1936), 1),
        technology("Radio", "Radio", Some(1936), 2),
    ])
}

fn aircraft_page() -> String {
    heading("Small_Airframes")
        + &table(
            &[
                "",
                "Airframe",
                "Weight",
                "Modules",
                "Production Cost",
                "Prerequisites",
            ],
            &[
                marked_row(
                    "Basic Small Airframe",
                    &[
                        "4",
                        "2/3",
                        "5",
                        &tech("Air_technology", "Basic_Small_Airframe"),
                    ],
                ),
                marked_row(
                    "Basic Carrier Airframe",
                    &[
                        "5",
                        "2/3",
                        "8.5",
                        &tech("Air_technology", "Basic_Small_Airframe"),
                    ],
                ),
            ],
        )
        + &heading("Medium_Airframes")
        + &heading("Engine_modules")
        + &table(
            &[
                "",
                "Module",
                "Eligible Frames",
                "Thrust",
                "Production Cost",
                "Prerequisites",
            ],
            &[marked_row(
                "1x Engine I",
                &[
                    &frames(&["All Small except Supersonic"]),
                    "11",
                    "12",
                    &tech("Air_technology", "Engines_I"),
                ],
            )],
        )
        + &heading("Weapon_modules")
        + &heading("Secondary_Weapons")
        + &table(
            &[
                "",
                "Type",
                "Eligible Frames",
                "Weight",
                "Production Cost",
                "Prerequisites",
            ],
            &[marked_row(
                "Airdropped Mines",
                &[
                    &frames(&["All Airframes"]),
                    "2",
                    "2",
                    &tech("Air_technology", "Radio"),
                ],
            )],
        )
        + &heading("Auxiliary_modules")
        + &heading("Electronics")
        + &table(
            &[
                "",
                "Module",
                "Eligible Frames",
                "Weight",
                "Production Cost",
                "Prerequisites",
            ],
            &[
                marked_row(
                    "Radio Navigation I",
                    &[
                        &frames(&["All Airframes"]),
                        "1",
                        "1",
                        &tech("Engineering_technology", "Radio"),
                    ],
                ),
                marked_row(
                    "Non-Strategic Material Usage",
                    &[
                        &frames(&["All Small"]),
                        "",
                        &cost("-7.5%"),
                        "Somebody's focus",
                    ],
                ),
            ],
        )
        + &heading("Defense_turrets")
}

#[test]
fn an_airframe_has_its_size_and_slots() {
    let page = parse_aircraft_designer(&aircraft_page(), &air_research());
    let airframes = &page.designer.airframes;
    assert_eq!(airframes.len(), 2);
    assert_eq!(airframes[0].id, "Basic_Small_Airframe");
    assert_eq!(airframes[0].size, "Small");
    assert_eq!(
        (airframes[0].weapon_slots, airframes[0].special_slots),
        (2, 3)
    );
    assert_eq!(airframes[0].cost, 5.0);
    assert_eq!(airframes[0].weight, 4.0);
    assert_eq!(
        airframes[0].requires,
        vec![vec!["Basic_Small_Airframe".to_string()]]
    );
    assert!(!airframes[0].carrier);
    assert!(airframes[1].carrier);
}

#[test]
fn an_air_module_has_its_slot_frames_and_thrust() {
    let page = parse_aircraft_designer(&aircraft_page(), &air_research());
    let engine = page.designer.module("1x_Engine_I").unwrap();
    assert_eq!(engine.slot, AirSlot::Engine);
    assert_eq!(engine.thrust, 11.0);
    assert_eq!(engine.cost, 12.0);
    assert_eq!(engine.frames[0].size, "Small");
    assert_eq!(engine.frames[0].except, "supersonic");
    let mines = page.designer.module("Airdropped_Mines").unwrap();
    assert_eq!(mines.slot, AirSlot::Weapon);
    assert!(!mines.main);
    assert_eq!(mines.frames[0].size, "");
}

#[test]
fn an_electronic_module_is_carried_once_per_type() {
    let page = parse_aircraft_designer(&aircraft_page(), &air_research());
    let radio = page.designer.module("Radio_Navigation_I").unwrap();
    assert_eq!(radio.slot, AirSlot::Special);
    assert_eq!(radio.unique, "Radio Navigation");
}

#[test]
fn an_air_module_needing_no_technology_is_left_out() {
    let page = parse_aircraft_designer(&aircraft_page(), &air_research());
    assert!(
        page.designer
            .module("Non-Strategic_Material_Usage")
            .is_none()
    );
    assert_eq!(page.designer.modules.len(), 3);
}

fn sea_research() -> TechnologyCatalog {
    TechnologyCatalog::new(vec![
        technology("1936_Destroyer", "1936 Destroyer", Some(1936), 0),
        technology("panzerschiffe", "panzerschiffe", None, 1),
        technology("1936_Heavy_Ship", "1936 Heavy Ship", Some(1936), 2),
        technology("Naval_Gunnery", "Naval Gunnery", Some(1936), 3),
    ])
}

const HULL_COLUMNS: [&str; 4] = ["", "Hull", "Modules<br>(fixed / custom)", "Production Cost"];
const MODULE_COLUMNS: [&str; 6] = [
    "",
    "Module",
    "Alternative Name",
    "Eligible Hulls",
    "Production Cost",
    "Prerequisites",
];

/// A battleship row, its name cell carrying two anchors as the page's do.
const BATTLESHIP: &str = "<tr><td><a href=\"/File:BB.png\" class=\"image\"><img alt=\"1936 Heavy Ship\" \
     src=\"/images/thumb/1/11/BB.png/150px-BB.png\"></a></td><td><span id=\"1936_Heavy_Ship\"></span>\
     <span id=\"1936_Battleship\"></span>1936 </td><td>7 / 4</td><td>3000</td></tr>";

fn ship_page() -> String {
    heading("Destroyer")
        + &table(
            &HULL_COLUMNS,
            &[hull_row("1936 Destroyer", "1936", &["6 / 2", "500"])],
        )
        + &heading("Cruiser")
        + &table(
            &HULL_COLUMNS,
            &[
                hull_row("Torpedo Cruiser", "Torpedo Cruiser", &["7 / 5", "1700"]),
                hull_row("Panzerschiff", "Panzerschiff", &["7 / 4", "3500"]),
            ],
        )
        + &heading("Battleship")
        + &table(&HULL_COLUMNS, &[BATTLESHIP.to_string()])
        + &heading("Carrier")
        + &heading("Submarine")
        + &heading("Convoy")
        + &heading("Engine")
        + &table(
            &MODULE_COLUMNS,
            &[marked_row(
                "Light Engine II",
                &[
                    "40,000 Shp Engine",
                    &frames(&[&hull_link("Destroyer", "All Destroyer")]),
                    &cost("+15%"),
                    &tech("Naval_technology", "1936_Destroyer"),
                ],
            )],
        )
        + &heading("Armor")
        + &heading("Deck_Armor")
        + &heading("Runway_Reinforcements")
        + &heading("Rapid_Fire_Guns")
        + &heading("Medium_Battery")
        + &table(
            &MODULE_COLUMNS,
            &[marked_row(
                "Heavy Cruiser Battery I",
                &[
                    "17 cm Cannon",
                    &frames(&[&format!(
                        "{} (without any {} or Light Cruiser Battery) except {}",
                        hull_link("Cruiser", "All Cruiser"),
                        hull_link("Rapid_Fire_Guns", "Rapid Fire Guns"),
                        hull_link("Panzerschiff", "Panzerschiff"),
                    )]),
                    "650",
                    &tech("Naval_support_technology", "Naval_Gunnery"),
                ],
            )],
        )
        + &heading("Heavy_Battery")
        + &table(
            &MODULE_COLUMNS,
            &[
                marked_row(
                    "Heavy Battery I",
                    &[
                        "28 cm Cannon",
                        &frames(&[
                            &hull_link("Panzerschiff", "Panzerschiff"),
                            "<a href=\"/Ship_designer#1936_Battleship\">1936 Heavy Ship</a>",
                            &hull_link("1936_Cruiser_ll", "Torpedo Cruiser"),
                        ]),
                        "1550",
                        &tech("Naval_support_technology", "Naval_Gunnery"),
                    ],
                ),
                marked_row(
                    "Super-Heavy Battery",
                    &[
                        "46 cm Cannon",
                        &frames(&[&hull_link("Battleship", "All Battleship")]),
                        "2000",
                        &tech("Naval_support_technology", "Super_Heavy_Guns"),
                    ],
                ),
            ],
        )
        + &heading("Secondary_Batteries")
}

#[test]
fn a_hull_has_its_full_name_class_and_slots() {
    let page = parse_ship_designer(&ship_page(), &sea_research());
    let hull = page.designer.hull("1936_Destroyer").unwrap();
    assert_eq!(hull.name, "1936 Destroyer");
    assert_eq!(hull.class, "Destroyer");
    assert_eq!((hull.fixed_slots, hull.custom_slots), (6, 2));
    assert_eq!(hull.cost, 500.0);
    assert_eq!(hull.requires, vec![vec!["1936_Destroyer".to_string()]]);
    assert!(hull.icon.ends_with("/images/1/11/1936_Destroyer.png"));
}

#[test]
fn a_hull_needs_the_technology_named_after_it_or_the_one_written_for_it() {
    let page = parse_ship_designer(&ship_page(), &sea_research());
    let hull = page.designer.hull("Panzerschiff").unwrap();
    assert_eq!(hull.requires, vec![vec!["panzerschiffe".to_string()]]);
    assert!(page.designer.hull("Torpedo_Cruiser").is_none());
    assert!(page.unknown.contains(&"Torpedo_Cruiser".to_string()));
    assert_eq!(page.designer.hulls.len(), 3);
}

#[test]
fn an_engine_is_priced_in_percent_and_carried_once() {
    let page = parse_ship_designer(&ship_page(), &sea_research());
    let engine = page.designer.module("Light_Engine_II").unwrap();
    assert_eq!(engine.family, "Engine");
    assert_eq!(engine.alt_name, "40,000 Shp Engine");
    assert_eq!((engine.cost, engine.cost_percent), (0.0, 15.0));
    assert_eq!(engine.unique, "Engine");
    assert_eq!(engine.hulls[0].class, "Destroyer");
}

#[test]
fn eligible_hulls_name_classes_hulls_exceptions_and_what_not_to_mix() {
    let page = parse_ship_designer(&ship_page(), &sea_research());
    let battery = page.designer.module("Heavy_Cruiser_Battery_I").unwrap();
    assert_eq!(battery.hulls.len(), 1);
    let rule = &battery.hulls[0];
    assert_eq!(rule.class, "Cruiser");
    assert_eq!(rule.except, vec!["Panzerschiff".to_string()]);
    assert_eq!(
        rule.without,
        vec![
            "Rapid Fire Guns".to_string(),
            "Light Cruiser Battery".to_string()
        ]
    );
    assert_eq!(battery.unique, "");
}

#[test]
fn an_eligible_hull_is_found_by_any_anchor_or_by_its_words() {
    let page = parse_ship_designer(&ship_page(), &sea_research());
    let battery = page.designer.module("Heavy_Battery_I").unwrap();
    let hulls: Vec<&str> = battery.hulls.iter().map(|r| r.hull.as_str()).collect();
    assert_eq!(
        hulls,
        ["Panzerschiff", "1936_Heavy_Ship", "Torpedo_Cruiser"]
    );
}

#[test]
fn a_ship_module_whose_technology_is_unknown_is_left_out() {
    let page = parse_ship_designer(&ship_page(), &sea_research());
    assert!(page.designer.module("Super-Heavy_Battery").is_none());
    assert!(page.unknown.contains(&"Super_Heavy_Guns".to_string()));
}
