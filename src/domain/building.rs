use serde::{Deserialize, Serialize};

/// Something civilian factories can build, as the Construction page lists it.
///
/// `icon` and `icon_page` are links to the wiki, as for a focus: no icon is ever downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Building {
    /// The row's anchor on the page, e.g. `Civilian_factory`.
    pub id: String,
    /// The name as the page writes it.
    pub name: String,
    /// The wiki's copy of its picture.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// The page's table it comes from, as the construction screen names its tab: `Industrie`
    /// (the buildings sharing a state's slots), `État` or `Province`.
    pub group: String,
    /// What one level costs, as the page writes it: `10800`, `500 + 500 * current level`.
    pub cost: String,
    /// The most levels it can have, as the page writes it: `20`, `3-10, depending on terrain`.
    pub max_level: String,
    /// Order across the page.
    pub position: i64,
}
