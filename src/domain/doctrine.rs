use serde::{Deserialize, Serialize};

/// A grand doctrine or a subdoctrine, as the land, naval and air doctrine pages list them.
///
/// A folder holds one grand doctrine at a time, and each of its tracks one subdoctrine: that
/// place is the doctrine's slot. Doctrines cost experience rather than time, so nothing here
/// dates anything. `icon` and `icon_page` are links to the wiki, as for a focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doctrine {
    /// The page's anchor, e.g. `Mobile_Warfare`; the folder is put in front when two pages
    /// share an anchor.
    pub id: String,
    /// The name as the page writes it.
    pub name: String,
    /// The wiki's copy of its icon.
    #[serde(default)]
    pub icon: String,
    /// The file's page on the wiki.
    #[serde(default)]
    pub icon_page: String,
    /// The page it comes from, as the catalog names it on screen: `Terre`, `Mer`, `Air`.
    pub folder: String,
    /// The track a subdoctrine belongs to (`Infantry`, `Submarines`…), `None` for a grand
    /// doctrine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    /// What it gives when picked, one line per effect.
    #[serde(default)]
    pub effects: Vec<String>,
    /// The milestones a subdoctrine's mastery unlocks, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestones: Vec<String>,
    /// A restriction the page states other than a DLC, e.g. `Communism`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restricted_to: Option<String>,
    /// Whether the German Reich starts the 1936 game with it.
    #[serde(default)]
    pub starting: bool,
    /// Order across the pages.
    pub position: i64,
}

impl Doctrine {
    /// Whether it is a grand doctrine rather than a subdoctrine.
    pub fn is_grand(&self) -> bool {
        self.track.is_none()
    }
}
