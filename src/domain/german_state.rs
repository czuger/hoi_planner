use serde::{Deserialize, Serialize};

/// One state Germany owns at the start, as the list of states describes it in 1936.
///
/// What it holds is the game's start, and stays so: nothing built in a plan is added to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GermanState {
    /// The game's state id, e.g. `42`.
    pub id: String,
    /// Its name, e.g. `Moselland`.
    pub name: String,
    /// Its category, which sets its building slots: `metropolis`, `rural`…
    pub category: String,
    /// Its infrastructure level.
    pub infrastructure: i64,
    /// Its building slots.
    pub slots: i64,
    /// The military factories it starts with.
    pub military: i64,
    /// The naval dockyards it starts with.
    pub dockyards: i64,
    /// The civilian factories it starts with.
    pub civilian: i64,
    /// Order across the page.
    pub position: i64,
}
