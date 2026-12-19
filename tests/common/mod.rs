//! What the integration tests share. Each test crate only uses part of it.
#![allow(dead_code)]

pub mod app;
pub mod construction_markup;
pub mod designer_markup;
pub mod doctrine_markup;
pub mod event_markup;
pub mod politics_markup;
pub mod technology_markup;
pub mod temp_store;
pub mod wiki_markup;

use hoi4_planner::domain::{
    AirModule, AirSlot, AircraftDesigner, Airframe, Building, Doctrine, Equipment, EventKind,
    Focus, FrameRule, GameEvent, GermanState, Hull, HullRule, ShipDesigner, ShipModule,
    StaffMember, TankChassis, TankDesigner, TankModule, TankSlot, TankUpgrade, Technology,
    UpgradeTier,
};

pub const FOCUS_ID: &str = "Fortify_the_Vaterland";
pub const WIKI: &str = "https://hoi4.paradoxwikis.com";

/// One catalog row, shaped as the parser hands it over.
pub fn focus(id: &str, name: &str, section: &str, position: i64) -> Focus {
    Focus {
        id: id.to_string(),
        name: name.to_string(),
        icon: format!("{WIKI}/images/f/f5/Goal_generic_construct_military.png"),
        icon_page: format!("{WIKI}/File:Goal_generic_construct_military.png"),
        section: section.to_string(),
        position,
        requires: Vec::new(),
        excludes: Vec::new(),
        description: String::new(),
        effects: Vec::new(),
    }
}

/// Three focuses across two branches: enough to test grouping and filtering.
pub fn catalog() -> Vec<Focus> {
    vec![
        focus(FOCUS_ID, "Fortify the Vaterland", "Rhineland Branch", 0),
        focus(
            "Rhineland",
            "Remilitarize the Rhineland",
            "Rhineland Branch",
            1,
        ),
        focus("Anschluss", "Anschluss", "Anschluss Sub-branch", 2),
    ]
}

/// One research catalog row, shaped as the parser hands it over.
pub fn technology(id: &str, name: &str, year: Option<i64>, position: i64) -> Technology {
    Technology {
        id: id.to_string(),
        name: name.to_string(),
        icon: format!("{WIKI}/images/9/94/{id}.png"),
        icon_page: format!("{WIKI}/File:{id}.png"),
        domain: "Industrie".to_string(),
        section: "Construction technologies".to_string(),
        position,
        year,
        base_days: year.map(|_| 220),
        requires: Vec::new(),
        excludes: Vec::new(),
        starting: Vec::new(),
    }
}

/// Two technologies a plan can attach, and a secret one.
pub fn technologies() -> Vec<Technology> {
    vec![
        technology("Construction_I", "Construction I", Some(1936), 0),
        technology("Construction_II", "Construction II", Some(1937), 1),
        technology("Jungle_Training", "Jungle Training", None, 2),
    ]
}

/// One staff catalog row, shaped as the import hands it over.
pub fn staff_member(id: &str, name: &str, section: &str, position: i64) -> StaffMember {
    StaffMember {
        id: id.to_string(),
        name: name.to_string(),
        icon: format!("{WIKI}/images/d/dd/{id}.png"),
        icon_page: format!("{WIKI}/File:{id}.png"),
        section: section.to_string(),
        position,
        requires: Vec::new(),
        excludes: Vec::new(),
    }
}

/// A theorist who needs a focus, a concern who needs nothing, and a general with no portrait.
pub fn staff() -> Vec<StaffMember> {
    let mut guderian = staff_member(
        "Heinz_Guderian__Theorists",
        "Heinz Guderian",
        "Theorists",
        0,
    );
    guderian.requires = vec![vec!["Rhineland".to_string()]];
    let mut halder = staff_member("Franz_Halder", "Franz Halder", "Generals", 2);
    halder.icon = String::new();
    halder.icon_page = String::new();
    vec![
        guderian,
        staff_member("Krupp", "Krupp", "Industrial concerns", 1),
        halder,
        staff_member("Porsche", "Porsche", "Tank designers", 3),
    ]
}

/// One producible item, shaped as the parser hands it over.
pub fn equipment_item(id: &str, name: &str, technology: &str, position: i64) -> Equipment {
    Equipment {
        id: id.to_string(),
        name: name.to_string(),
        icon: format!("{WIKI}/images/0/08/{id}.png"),
        icon_page: format!("{WIKI}/File:{id}.png"),
        technology: technology.to_string(),
        domain: "Infanterie".to_string(),
        cost: 0.5,
        naval: false,
        position,
    }
}

/// An item of each research catalog technology that unlocks one, and a hull.
pub fn equipment() -> Vec<Equipment> {
    let mut destroyer = equipment_item("1936_Destroyer", "1936 Destroyer", "Construction_II", 1);
    destroyer.domain = "Marine".to_string();
    destroyer.cost = 500.0;
    destroyer.naval = true;
    vec![
        equipment_item("Weapons_I", "Weapons I", "Construction_I", 0),
        destroyer,
    ]
}

/// One doctrine, shaped as the parser hands it over: a subdoctrine when a track is given.
pub fn doctrine(id: &str, folder: &str, track: Option<&str>, position: i64) -> Doctrine {
    Doctrine {
        id: id.to_string(),
        name: id.replace('_', " "),
        icon: format!("{WIKI}/images/8/80/{id}.png"),
        icon_page: format!("{WIKI}/File:{id}.png"),
        folder: folder.to_string(),
        track: track.map(ToString::to_string),
        effects: vec!["Planning Speed: +20%".to_string()],
        milestones: Vec::new(),
        restricted_to: None,
        starting: false,
        position,
    }
}

/// A grand doctrine Germany starts with, another of the same folder, and a subdoctrine.
pub fn doctrines() -> Vec<Doctrine> {
    let mut mobile = doctrine("Mobile_Warfare", "Terre", None, 0);
    mobile.starting = true;
    vec![
        mobile,
        doctrine("Superior_Firepower", "Terre", None, 1),
        doctrine("Wolfpacks", "Mer", Some("Submarines"), 2),
    ]
}

/// One event or decision, shaped as the parser hands it over.
pub fn game_event(id: &str, name: &str, kind: EventKind, position: i64) -> GameEvent {
    GameEvent {
        id: id.to_string(),
        name: name.to_string(),
        kind,
        section: "Événements allemands".to_string(),
        icon: String::new(),
        options: Vec::new(),
        cost: None,
        requires: Vec::new(),
        position,
    }
}

/// An event fired by a focus, with two options, and a decision.
pub fn events() -> Vec<GameEvent> {
    let mut anschluss = game_event("germany.4", "Anschluss", EventKind::Event, 0);
    anschluss.options = vec!["Yes".to_string(), "No".to_string()];
    anschluss.requires = vec![vec!["Anschluss".to_string()]];
    let mut norwegen = game_event(
        "GER_reichskommissariat_norwegen",
        "Reichskommissariat Norwegen",
        EventKind::Decision,
        1,
    );
    norwegen.section = "Reichskommissariat decisions".to_string();
    norwegen.cost = Some(25);
    vec![anschluss, norwegen]
}

/// One building, shaped as the parser hands it over.
pub fn building(id: &str, group: &str, position: i64) -> Building {
    Building {
        id: id.to_string(),
        name: id.replace('_', " "),
        icon: format!("{WIKI}/images/5/5a/{id}.png"),
        icon_page: format!("{WIKI}/File:{id}.png"),
        group: group.to_string(),
        cost: "10800".to_string(),
        max_level: "20".to_string(),
        position,
    }
}

/// A shared building and a state one.
pub fn buildings() -> Vec<Building> {
    vec![
        building("Civilian_factory", "Industrie", 0),
        building("Infrastructure", "État", 1),
    ]
}

/// One German state, shaped as the parser hands it over.
pub fn german_state(id: &str, name: &str, position: i64) -> GermanState {
    GermanState {
        id: id.to_string(),
        name: name.to_string(),
        category: "city".to_string(),
        infrastructure: 4,
        slots: 6,
        military: 1,
        dockyards: 0,
        civilian: 2,
        position,
    }
}

/// Two German states.
pub fn states() -> Vec<GermanState> {
    vec![
        german_state("50", "Rheinland", 0),
        german_state("51", "Moselland", 1),
    ]
}

/// One tank module, shaped as the parser hands it over.
pub fn tank_module(id: &str, slot: TankSlot, cost: f64, position: i64) -> TankModule {
    TankModule {
        id: id.to_string(),
        name: id.replace('_', " "),
        icon: format!("{WIKI}/images/a/a1/{id}.png"),
        icon_page: format!("{WIKI}/File:{id}.png"),
        slot,
        family: String::new(),
        chassis: Vec::new(),
        size: String::new(),
        cost,
        cost_percent: 0.0,
        default: false,
        requires: Vec::new(),
        special_project: String::new(),
        position,
    }
}

/// A medium chassis that needs Construction I, an engine, a radio that needs Construction II,
/// and the engine's upgrades.
pub fn tank_designer() -> TankDesigner {
    let chassis = TankChassis {
        id: "Basic_Medium_Tank_Chassis".to_string(),
        name: "Basic Medium Tank Chassis".to_string(),
        icon: format!("{WIKI}/images/b/b1/Medium.png"),
        icon_page: format!("{WIKI}/File:Medium.png"),
        kind: "Medium".to_string(),
        cost: 3.75,
        requires: vec![vec!["Construction_I".to_string()]],
        position: 0,
    };
    let mut radio = tank_module("Basic_Radio", TankSlot::Special, 0.5, 1);
    radio.requires = vec![vec!["Construction_II".to_string()]];
    let engine = TankUpgrade {
        slot: TankSlot::Engine,
        cost_per_level: 0.1,
        tiers: vec![UpgradeTier {
            up_to: 4,
            requires: Vec::new(),
        }],
    };
    TankDesigner::new(
        vec![chassis],
        vec![
            tank_module("Gasoline_Engine", TankSlot::Engine, 1.0, 0),
            radio,
        ],
        vec![engine],
    )
}

/// A small airframe that needs Basic Small Airframe, an engine and a light machine gun.
pub fn aircraft_designer() -> AircraftDesigner {
    let airframe = Airframe {
        id: "Basic_Small_Airframe".to_string(),
        name: "Basic Small Airframe".to_string(),
        icon: format!("{WIKI}/images/c/c1/Light_plane.png"),
        icon_page: format!("{WIKI}/File:Light_plane.png"),
        size: "Small".to_string(),
        carrier: false,
        supersonic: false,
        cost: 5.0,
        weight: 4.0,
        weapon_slots: 2,
        special_slots: 3,
        requires: vec![vec!["Basic_Small_Airframe".to_string()]],
        special_project: String::new(),
        position: 0,
    };
    let module = |id: &str, slot: AirSlot, cost: f64, position: i64| AirModule {
        id: id.to_string(),
        name: id.replace('_', " "),
        icon: String::new(),
        icon_page: String::new(),
        slot,
        family: String::new(),
        frames: vec![FrameRule {
            size: "Small".to_string(),
            except: String::new(),
            secondary: false,
        }],
        main: slot == AirSlot::Weapon,
        unique: String::new(),
        cost,
        cost_percent: 0.0,
        weight: 1.0,
        thrust: if slot == AirSlot::Engine { 11.0 } else { 0.0 },
        requires: Vec::new(),
        special_project: String::new(),
        position,
    };
    AircraftDesigner::new(
        vec![airframe],
        vec![
            module("1x_Engine_I", AirSlot::Engine, 12.0, 0),
            module("2x_Light_Machine_Gun", AirSlot::Weapon, 1.0, 1),
        ],
    )
}

/// A ship designer of one destroyer hull, an engine priced in percent and a gun.
pub fn ship_designer() -> ShipDesigner {
    let hull = Hull {
        id: "1936_Destroyer".to_string(),
        name: "1936 Destroyer".to_string(),
        icon: format!("{WIKI}/images/2/26/Destroyer.png"),
        icon_page: format!("{WIKI}/File:Destroyer.png"),
        class: "Destroyer".to_string(),
        cost: 500.0,
        fixed_slots: 6,
        custom_slots: 2,
        requires: vec![vec!["1936_Destroyer".to_string()]],
        position: 0,
    };
    let module = |id: &str, family: &str, cost: f64, cost_percent: f64, position: i64| ShipModule {
        id: id.to_string(),
        name: id.replace('_', " "),
        alt_name: String::new(),
        icon: String::new(),
        icon_page: String::new(),
        family: family.to_string(),
        hulls: vec![HullRule {
            class: "Destroyer".to_string(),
            hull: String::new(),
            except: Vec::new(),
            without: Vec::new(),
        }],
        unique: String::new(),
        cost,
        cost_percent,
        requires: Vec::new(),
        special_project: String::new(),
        position,
    };
    ShipDesigner::new(
        vec![hull],
        vec![
            module("Light_Engine_II", "Engine", 0.0, 15.0, 0),
            module("Light_Battery_I", "Rapid_Fire_Guns", 90.0, 0.0, 1),
        ],
    )
}
