use serde::{Deserialize, Serialize};

/// Factories set to produce one item from the date of the focus it is written on.
///
/// Nothing is computed from it: the plan keeps how many factories are committed, not what they
/// turn out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductionLine {
    /// The id of the item, from the equipment catalog.
    pub equipment: String,
    /// How many military factories, or dockyards for a hull, are set on it.
    pub factories: i64,
    /// The designer the line is run by, a staff id, if one is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub designer: Option<String>,
}
