use serde::{Deserialize, Serialize};

/// The slot of a tank design a module goes into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TankSlot {
    /// The main armament, which the turret must be large enough for.
    Weapon,
    /// The turret or fixed superstructure.
    Turret,
    /// The suspension, required.
    Suspension,
    /// The armor type, required.
    Armor,
    /// The engine type, required.
    Engine,
    /// One of the four special slots.
    Special,
}

/// A module of the tank designer: what one slot of a design can hold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TankModule {
    /// The row's anchor, with its table after it when an earlier table used it
    /// (`Heavy_Machine_Gun__Secondary_Turrets`).
    pub id: String,
    /// The name as the page writes it.
    pub name: String,
    /// The wiki's copy of its picture.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// The slot it goes into.
    pub slot: TankSlot,
    /// The table it comes from, which some rules count by: `tracked`, `non_tracked`,
    /// `armament`, `flamethrower`, `secondary_turret`, `radio`, `special`, `unique`, or empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub family: String,
    /// The chassis types it fits, every one when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chassis: Vec<String>,
    /// A turret's largest armament, or a weapon's size: `Small`, `Medium`, `Heavy` or
    /// `Super-Heavy`; empty for the others.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub size: String,
    /// What it adds to the design's cost in factory output.
    #[serde(default)]
    pub cost: f64,
    /// What it changes the design's cost by, in percent.
    #[serde(default)]
    pub cost_percent: f64,
    /// Whether a new design starts with it: the default engine, suspension and armor.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub default: bool,
    /// The technologies it needs, as groups each needing one of its ids researched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Vec<String>>,
    /// The special project it needs instead, by name, which the research tree does not carry;
    /// empty when none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub special_project: String,
    /// Order on the page.
    pub position: i64,
}
