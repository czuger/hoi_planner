use std::collections::{BTreeMap, HashMap};

/// Something a plan keeps a snapshot of on every focus that changes it: a production line, a
/// construction project.
///
/// The first snapshot down the plan starts it, each later one replaces what it was, and one
/// that stops it ends it.
pub trait Snapshot: Clone + PartialEq {
    /// Its id in the plan, shared by every snapshot of it.
    fn key(&self) -> &str;
    /// Whether this snapshot stops it: no factory left on it.
    fn is_stop(&self) -> bool;
}

/// What one focus does to one line or project: what it is from its date, and what it was just
/// before.
///
/// This walk down the plan is made in `static/snapshots.js` too, where the screens draw what
/// runs at each focus; change the rule in one and change it in the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotChange<T> {
    /// It from the focus's date.
    pub now: T,
    /// It just before, if it was running; `None` when the focus starts it.
    pub before: Option<T>,
}

impl<T: Snapshot> SnapshotChange<T> {
    /// Whether the focus stops it.
    pub fn stops(&self) -> bool {
        self.now.is_stop()
    }
}

/// What each focus of `focus_ids` does to what the plan keeps snapshots of, walking down it.
///
/// The first snapshot starts it, each later one changes it, and a stop ends it. A snapshot
/// changing nothing is left out, and so is one stopping what is not running. Focuses changing
/// nothing are absent.
pub fn snapshot_changes<T: Snapshot>(
    focus_ids: &[String],
    snapshots: &BTreeMap<String, Vec<T>>,
) -> BTreeMap<String, Vec<SnapshotChange<T>>> {
    let mut running: HashMap<&str, &T> = HashMap::new();
    let mut changes = BTreeMap::new();
    for focus_id in focus_ids {
        let Some(taken) = snapshots.get(focus_id) else {
            continue;
        };
        let mut here = Vec::new();
        for snapshot in taken {
            let before = running.get(snapshot.key()).copied();
            if before == Some(snapshot) || (before.is_none() && snapshot.is_stop()) {
                continue;
            }
            if snapshot.is_stop() {
                running.remove(snapshot.key());
            } else {
                running.insert(snapshot.key(), snapshot);
            }
            here.push(SnapshotChange {
                now: snapshot.clone(),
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
    use crate::domain::ProductionLine;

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
        let changes = snapshot_changes(&order(&["A", "B"]), &production);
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
        let changes = snapshot_changes(&order(&["A", "B", "C"]), &production);
        assert!(changes["B"][0].stops());
        assert!(!changes.contains_key("C"));
    }

    #[test]
    fn a_snapshot_dragged_above_the_start_becomes_the_start() {
        let production = BTreeMap::from([
            ("A".to_string(), vec![line("l1", "Weapons_I", 5)]),
            ("B".to_string(), vec![line("l1", "Weapons_I", 10)]),
        ]);
        let changes = snapshot_changes(&order(&["B", "A"]), &production);
        assert_eq!(changes["B"][0].before, None);
        assert_eq!(changes["A"][0].before, Some(line("l1", "Weapons_I", 10)));
    }

    #[test]
    fn a_snapshot_changing_nothing_is_left_out() {
        let production = BTreeMap::from([
            ("A".to_string(), vec![line("l1", "Truck", 3)]),
            ("B".to_string(), vec![line("l1", "Truck", 3)]),
        ]);
        let changes = snapshot_changes(&order(&["A", "B"]), &production);
        assert!(!changes.contains_key("B"));
    }

    #[test]
    fn a_focus_out_of_the_order_changes_nothing() {
        let production = BTreeMap::from([("Gone".to_string(), vec![line("l1", "Truck", 3)])]);
        assert!(snapshot_changes(&order(&["A"]), &production).is_empty());
    }
}
