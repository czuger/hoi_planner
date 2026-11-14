use serde::{Deserialize, Serialize};

/// Something a factory or a dockyard can produce, as a technology's page shows it unlocked.
///
/// With every DLC on, tanks, planes and ships are designed in game: what the pages give for them
/// is the chassis, airframe or hull, priced without its modules. `icon` and `icon_page` are links
/// to the wiki, as for a focus: no icon is ever downloaded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    /// The name, underscored as the wiki anchors it, e.g. `Weapons_I`.
    pub id: String,
    /// The name as the page writes it.
    pub name: String,
    /// The wiki's copy of its picture.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// The id of the technology that unlocks it.
    pub technology: String,
    /// That technology's research area, which is the page it comes from.
    pub domain: String,
    /// What one unit costs in factory output.
    pub cost: f64,
    /// Whether dockyards build it rather than military factories.
    #[serde(default)]
    pub naval: bool,
    /// Order across the pages.
    pub position: i64,
}
