use serde::{Deserialize, Serialize};

/// The kind of slot of an aircraft design a module goes into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AirSlot {
    /// A weapon slot, the first of which is the main armament.
    Weapon,
    /// The engine slot, required.
    Engine,
    /// A special, or auxiliary, slot.
    Special,
}

/// One of the airframes a module fits, as an item of its *Eligible Frames* cell says it:
/// `All Small except Carrier Airframes`, `All Medium as secondary armament`, `All Airframes`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameRule {
    /// The airframe size it names, every size when empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub size: String,
    /// The airframes of that size it leaves out: `carrier` or `supersonic`; none when empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub except: String,
    /// Whether it goes only in a secondary weapon slot there, not as the main armament.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub secondary: bool,
}

/// A module of the aircraft designer: what one slot of a design can hold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AirModule {
    /// The row's anchor (`Armor_Plates_(Small)`), with its table after it when an earlier
    /// table used it.
    pub id: String,
    /// The name as the page writes it.
    pub name: String,
    /// The wiki's copy of its picture.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// The kind of slot it goes into.
    pub slot: AirSlot,
    /// The table it comes from: `Fighter_Weapons`, `Electronics`, …
    pub family: String,
    /// The airframes it fits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frames: Vec<FrameRule>,
    /// Whether it can be the main armament: the secondary weapons cannot.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub main: bool,
    /// The modules of which a design carries one at most share this name (a radar of either
    /// generation, a unique module); empty when it can be carried several times.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unique: String,
    /// What it adds to the design's cost in factory output.
    #[serde(default)]
    pub cost: f64,
    /// What it changes the design's cost by, in percent.
    #[serde(default)]
    pub cost_percent: f64,
    /// What it weighs.
    #[serde(default)]
    pub weight: f64,
    /// An engine's thrust.
    #[serde(default)]
    pub thrust: f64,
    /// The technologies it needs, as groups each needing one of its ids researched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Vec<String>>,
    /// The special project it needs instead, by name; empty when none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub special_project: String,
    /// Order on the page.
    pub position: i64,
}
