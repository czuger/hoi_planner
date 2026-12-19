use serde::{Deserialize, Serialize};

/// One of the hulls a module fits, as an item of its *Eligible Hulls* cell says it:
/// `All Cruiser (without any Heavy Cruiser Battery) except Panzerschiff`, `1940 Submarine`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HullRule {
    /// The class of hulls it names (`Cruiser`), empty when it names one hull.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub class: String,
    /// The hull it names, empty when it names a class.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hull: String,
    /// The hulls of that class it leaves out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub except: Vec<String>,
    /// What a design holding it must not also hold, by name or table: `Heavy Cruiser Battery`,
    /// `Rapid Fire Guns`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without: Vec<String>,
}

/// A module of the ship designer: what one slot of a design can hold. Its table decides the
/// slots it goes into.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipModule {
    /// The row's anchor (`Light_Battery_I`), with its table after it when an earlier table
    /// used it.
    pub id: String,
    /// The name as the page writes it.
    pub name: String,
    /// What the game also calls it: `85 mm RF. Cannon`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alt_name: String,
    /// The wiki's copy of its picture.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// The table it comes from: `Engine`, `Rapid_Fire_Guns`, `Radar`, …
    pub family: String,
    /// The hulls it fits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hulls: Vec<HullRule>,
    /// The modules of which a design carries one at most share this name (an engine, an armor
    /// scheme, a radar); empty when it can be carried several times.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unique: String,
    /// What it adds to the design's cost in dockyard output.
    #[serde(default)]
    pub cost: f64,
    /// What it changes the design's cost by, in percent.
    #[serde(default)]
    pub cost_percent: f64,
    /// The technologies it needs, as groups each needing one of its ids researched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Vec<String>>,
    /// The special project it needs instead, by name; empty when none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub special_project: String,
    /// Order on the page.
    pub position: i64,
}
