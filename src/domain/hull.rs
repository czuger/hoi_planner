use serde::{Deserialize, Serialize};

/// A hull as the ship designer offers it: what a ship design is built on, with its class, which
/// decides its fixed slots, and as many custom slots as it has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hull {
    /// Its full name underscored, e.g. `1936_Destroyer`, `Converted_Battleship`.
    pub id: String,
    /// Its full name, e.g. `1936 Destroyer`.
    pub name: String,
    /// The wiki's copy of its picture.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// The table it is listed in: `Destroyer`, `Cruiser`, `Battleship`, `Carrier` or
    /// `Submarine`.
    pub class: String,
    /// What the bare hull costs in dockyard output.
    pub cost: f64,
    /// How many fixed slots it has, the class's.
    pub fixed_slots: usize,
    /// How many custom slots it has.
    pub custom_slots: usize,
    /// The technologies it needs, as groups each needing one of its ids researched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Vec<String>>,
    /// Order on the page.
    pub position: i64,
}
