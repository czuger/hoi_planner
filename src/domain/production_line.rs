use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::domain::{Snapshot, SnapshotChange};

/// What one focus does to one production line.
pub type ProductionChange = SnapshotChange<ProductionLine>;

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

impl Snapshot for ProductionLine {
    fn key(&self) -> &str {
        &self.line
    }

    fn is_stop(&self) -> bool {
        self.factories == 0
    }
}

/// Gives every snapshot with no line id one of its own, as each was a line of its own in a
/// plan from before lines could change. Focuses are taken in key order, so a plan is always
/// numbered the same way, and an id already in use is skipped.
pub fn assign_line_ids(production: &mut BTreeMap<String, Vec<ProductionLine>>) {
    let used: BTreeSet<String> = production
        .values()
        .flatten()
        .map(|line| line.line.clone())
        .filter(|id| !id.is_empty())
        .collect();
    let mut fresh = (1..)
        .map(|n| format!("l{n}"))
        .filter(|id| !used.contains(id));
    for line in production.values_mut().flatten() {
        if line.line.is_empty() {
            // safe: the range is endless, and `used` is finite.
            line.line = fresh.next().unwrap_or_default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: &str, equipment: &str, factories: i64) -> ProductionLine {
        ProductionLine {
            line: id.to_string(),
            equipment: equipment.to_string(),
            factories,
            designer: None,
        }
    }

    #[test]
    fn unnumbered_snapshots_get_ids_no_line_uses() {
        let mut production = BTreeMap::from([
            (
                "A".to_string(),
                vec![line("", "Truck", 3), line("l1", "Weapons_I", 2)],
            ),
            ("B".to_string(), vec![line("", "Truck", 4)]),
        ]);
        assign_line_ids(&mut production);
        assert_eq!(production["A"][0].line, "l2");
        assert_eq!(production["A"][1].line, "l1");
        assert_eq!(production["B"][0].line, "l3");
    }
}
