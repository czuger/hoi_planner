use serde::{Deserialize, Serialize};

/// A tank chassis as the tank designer offers it: the frame every other module is built on.
///
/// Its id is the row's anchor on the designer page, which is also the chassis's id in the
/// equipment catalog, so a design built on it is produced in its place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TankChassis {
    /// The row's anchor, e.g. `Basic_Medium_Tank_Chassis`.
    pub id: String,
    /// The name as the page writes it.
    pub name: String,
    /// The wiki's copy of its picture.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// Its type, which decides the turrets and modules it takes: `Light`, `Medium`, `Heavy`,
    /// `Super-Heavy`, `Modern` or `Amphibious`.
    pub kind: String,
    /// What the bare chassis costs in factory output.
    pub cost: f64,
    /// The technologies it needs, as groups each needing one of its ids researched.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Vec<String>>,
    /// Order on the page.
    pub position: i64,
}
