use serde::{Deserialize, Serialize};

use crate::domain::{Snapshot, SnapshotChange};

/// What one focus does to one construction project.
pub type ConstructionChange = SnapshotChange<ConstructionProject>;

/// One construction project as it stands from the date of the focus it is written on: so many
/// levels of a building in a state, with the civilian factories assigned to it.
///
/// Kept like a production line: the first snapshot down the plan starts it, each later one
/// replaces what it was, and one with no factory stops it. Nothing is computed from it, not
/// even when it would be done: the plan keeps where the civilian factories go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConstructionProject {
    /// The project's id in the plan, shared by every snapshot of it.
    pub project: String,
    /// The id of the building, from the building catalog.
    pub building: String,
    /// The id of the state it is built in, from the state catalog.
    pub state: String,
    /// How many levels of the building are queued.
    pub levels: i64,
    /// How many civilian factories are assigned to it; none stops it.
    pub factories: i64,
}

impl Snapshot for ConstructionProject {
    fn key(&self) -> &str {
        &self.project
    }

    fn is_stop(&self) -> bool {
        self.factories == 0
    }
}
