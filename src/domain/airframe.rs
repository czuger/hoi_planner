use serde::{Deserialize, Serialize};

/// An airframe as the aircraft designer offers it: the frame an aircraft design is built on,
/// with as many weapon and special slots as it has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Airframe {
    /// The row's anchor, e.g. `Basic_Small_Airframe`.
    pub id: String,
    /// The name as the page writes it.
    pub name: String,
    /// The wiki's copy of its picture.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// Its size, which decides the modules it takes: `Small`, `Medium` or `Large`.
    pub size: String,
    /// Whether it flies from carriers, which some modules exclude.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carrier: bool,
    /// Whether it is the supersonic airframe, which some modules exclude.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub supersonic: bool,
    /// What the bare airframe costs in factory output.
    pub cost: f64,
    /// Its own weight, which the engines' thrust must carry with the modules'.
    #[serde(default)]
    pub weight: f64,
    /// How many weapon slots it has, the first being the main armament.
    pub weapon_slots: usize,
    /// How many special slots it has.
    pub special_slots: usize,
    /// The technologies it needs, as groups each needing one of its ids researched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Vec<String>>,
    /// The special project it needs instead, by name; empty when none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub special_project: String,
    /// Order on the page.
    pub position: i64,
}
