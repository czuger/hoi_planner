use serde::{Deserialize, Serialize};

/// Whether an entry is an event, which fires and offers options, or a decision, which is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    /// Fired by a focus, another event or the state of the world; the player picks an option.
    Event,
    /// Taken by the player, usually for political power.
    Decision,
}

/// An event or a decision of the German pages.
///
/// What it needs is said the way a focus says it, in groups of focus ids resolved against the
/// focus catalog: an event is fired by a focus, or by an event that is, and a decision names
/// the focuses it needs. Anything else it waits for (a war, a flag, a date) is not a plan's to
/// decide and is left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameEvent {
    /// The game's own id when the page gives it (`germany.4`, `GER_reichskommissariat_norwegen`),
    /// the page's anchor otherwise.
    pub id: String,
    /// The title as the page writes it.
    pub name: String,
    /// An event or a decision.
    pub kind: EventKind,
    /// Where it is listed: the event page, or the decision category.
    pub section: String,
    /// The wiki's copy of a decision's icon; events have none.
    #[serde(default)]
    pub icon: String,
    /// The options an event offers, in order; a decision has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// What a decision costs in political power.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<i64>,
    /// Groups of focus ids: every group needs one of its focuses taken.
    #[serde(default)]
    pub requires: Vec<Vec<String>>,
    /// Order across the pages.
    pub position: i64,
}
