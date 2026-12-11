use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::domain::ProductionLine;

/// What one focus does to one production line: what the line is from its date, and what it
/// was just before.
///
/// This walk down the plan is made in `static/production.js` too, where the screen draws the
/// lines running at each focus; change the rule in one and change it in the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductionChange {
    /// The line from the focus's date.
    pub now: ProductionLine,
    /// The line just before, if it was running; `None` when the focus starts it.
    pub before: Option<ProductionLine>,
}

impl ProductionChange {
    /// Whether the focus stops the line.
    pub fn stops(&self) -> bool {
        self.now.factories == 0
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

/// What each focus of `focus_ids` does to the production lines, walking down the plan.
///
/// The first snapshot of a line starts it, each later one changes it, and one with no factory
/// stops it. A snapshot changing nothing is left out, and so is one stopping a line that is not
/// running. Focuses changing nothing are absent.
pub fn production_changes(
    focus_ids: &[String],
    production: &BTreeMap<String, Vec<ProductionLine>>,
) -> BTreeMap<String, Vec<ProductionChange>> {
    let mut running: HashMap<&str, &ProductionLine> = HashMap::new();
    let mut changes = BTreeMap::new();
    for focus_id in focus_ids {
        let Some(lines) = production.get(focus_id) else {
            continue;
        };
        let mut here = Vec::new();
        for line in lines {
            let before = running.get(line.line.as_str()).copied();
            if before == Some(line) || (before.is_none() && line.factories == 0) {
                continue;
            }
            if line.factories == 0 {
                running.remove(line.line.as_str());
            } else {
                running.insert(&line.line, line);
            }
            here.push(ProductionChange {
                now: line.clone(),
                before: before.cloned(),
            });
        }
        if !here.is_empty() {
            changes.insert(focus_id.clone(), here);
        }
    }
    changes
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

    fn order(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn the_first_snapshot_starts_a_line_and_a_later_one_changes_it() {
        let production = BTreeMap::from([
            ("A".to_string(), vec![line("l1", "Weapons_I", 5)]),
            ("B".to_string(), vec![line("l1", "Weapons_I", 10)]),
        ]);
        let changes = production_changes(&order(&["A", "B"]), &production);
        assert_eq!(changes["A"][0].before, None);
        assert_eq!(changes["B"][0].before, Some(line("l1", "Weapons_I", 5)));
        assert_eq!(changes["B"][0].now.factories, 10);
    }

    #[test]
    fn no_factory_stops_a_line_and_it_runs_no_more() {
        let production = BTreeMap::from([
            ("A".to_string(), vec![line("l1", "Truck", 3)]),
            ("B".to_string(), vec![line("l1", "Truck", 0)]),
            ("C".to_string(), vec![line("l1", "Truck", 0)]),
        ]);
        let changes = production_changes(&order(&["A", "B", "C"]), &production);
        assert!(changes["B"][0].stops());
        assert!(!changes.contains_key("C"));
    }

    #[test]
    fn a_snapshot_dragged_above_the_start_becomes_the_start() {
        let production = BTreeMap::from([
            ("A".to_string(), vec![line("l1", "Weapons_I", 5)]),
            ("B".to_string(), vec![line("l1", "Weapons_I", 10)]),
        ]);
        let changes = production_changes(&order(&["B", "A"]), &production);
        assert_eq!(changes["B"][0].before, None);
        assert_eq!(changes["A"][0].before, Some(line("l1", "Weapons_I", 10)));
    }

    #[test]
    fn a_snapshot_changing_nothing_is_left_out() {
        let production = BTreeMap::from([
            ("A".to_string(), vec![line("l1", "Truck", 3)]),
            ("B".to_string(), vec![line("l1", "Truck", 3)]),
        ]);
        let changes = production_changes(&order(&["A", "B"]), &production);
        assert!(!changes.contains_key("B"));
    }

    #[test]
    fn a_focus_out_of_the_order_changes_nothing() {
        let production = BTreeMap::from([("Gone".to_string(), vec![line("l1", "Truck", 3)])]);
        assert!(production_changes(&order(&["A"]), &production).is_empty());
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
