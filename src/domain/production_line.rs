use serde::{Deserialize, Serialize};

/// One production line as it stands from the date of the focus it is written on.
///
/// A plan keeps a snapshot of a line on every focus that changes it: the first one down the
/// plan starts it, each later one replaces what it was, and one with no factory stops it.
/// Nothing is computed from it: the plan keeps how many factories are committed, not what they
/// turn out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductionLine {
    /// The line's id in the plan, shared by every snapshot of it; empty in a plan from before
    /// lines could change, until `assign_line_ids` numbers it.
    #[serde(default)]
    pub line: String,
    /// The id of the item, from the equipment catalog.
    pub equipment: String,
    /// How many military factories, or dockyards for a hull, are set on it; none stops it.
    pub factories: i64,
    /// The designer the line is run by, a staff id, if one is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub designer: Option<String>,
}
