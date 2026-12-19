use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::domain::{Design, Hull, ShipModule};

/// The ship designer: the hulls and the modules a design is made of, in page order, as
/// `data/ship_designer.json` holds them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShipDesigner {
    /// The hulls the designer takes.
    pub hulls: Vec<Hull>,
    /// The modules of every slot.
    pub modules: Vec<ShipModule>,
    #[serde(skip)]
    hulls_by_id: HashMap<String, usize>,
    #[serde(skip)]
    modules_by_id: HashMap<String, usize>,
}

impl ShipDesigner {
    /// Builds the lookups, the hulls and the modules sorted by their place on the page.
    pub fn new(mut hulls: Vec<Hull>, mut modules: Vec<ShipModule>) -> ShipDesigner {
        hulls.sort_by_key(|entry| entry.position);
        modules.sort_by_key(|entry| entry.position);
        let hulls_by_id = index(hulls.iter().map(|entry| &entry.id));
        let modules_by_id = index(modules.iter().map(|entry| &entry.id));
        ShipDesigner {
            hulls,
            modules,
            hulls_by_id,
            modules_by_id,
        }
    }

    /// The hull with this id, if the designer has it.
    pub fn hull(&self, hull_id: &str) -> Option<&Hull> {
        self.hulls_by_id
            .get(hull_id)
            .and_then(|&at| self.hulls.get(at))
    }

    /// The module with this id, if the designer has it.
    pub fn module(&self, module_id: &str) -> Option<&ShipModule> {
        self.modules_by_id
            .get(module_id)
            .and_then(|&at| self.modules.get(at))
    }

    /// What a design costs to produce: its hull and its modules added up, then changed by the
    /// modules' percents (the engines and armor are priced so). The same sum as the ship's
    /// `cost` in `static/design_kinds.js`: change one and change the other.
    pub fn cost(&self, design: &Design) -> f64 {
        let modules: Vec<&ShipModule> = design
            .modules
            .values()
            .filter_map(|id| self.module(id))
            .collect();
        let flat = self.hull(&design.chassis).map_or(0.0, |h| h.cost)
            + modules.iter().map(|m| m.cost).sum::<f64>();
        let percent: f64 = modules.iter().map(|m| m.cost_percent).sum();
        flat * (1.0 + percent / 100.0)
    }

    /// Whether there is nothing to design with.
    pub fn is_empty(&self) -> bool {
        self.hulls.is_empty() || self.modules.is_empty()
    }
}

fn index<'a>(ids: impl Iterator<Item = &'a String>) -> HashMap<String, usize> {
    ids.enumerate().map(|(at, id)| (id.clone(), at)).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::domain::DesignKind;

    fn module(id: &str, cost: f64, cost_percent: f64) -> ShipModule {
        ShipModule {
            id: id.to_string(),
            name: id.to_string(),
            alt_name: String::new(),
            icon: String::new(),
            icon_page: String::new(),
            family: String::new(),
            hulls: Vec::new(),
            unique: String::new(),
            cost,
            cost_percent,
            requires: Vec::new(),
            special_project: String::new(),
            position: 0,
        }
    }

    #[test]
    fn a_design_costs_its_hull_and_modules_changed_by_their_percents() {
        let hull = Hull {
            id: "H".to_string(),
            name: "H".to_string(),
            icon: String::new(),
            icon_page: String::new(),
            class: "Destroyer".to_string(),
            cost: 500.0,
            fixed_slots: 6,
            custom_slots: 2,
            requires: Vec::new(),
            position: 0,
        };
        let designer = ShipDesigner::new(
            vec![hull],
            vec![module("Gun", 100.0, 0.0), module("Engine", 0.0, 12.5)],
        );
        let design = Design {
            design: "s1".to_string(),
            kind: DesignKind::Ship,
            name: String::new(),
            chassis: "H".to_string(),
            modules: BTreeMap::from([
                ("battery".to_string(), "Gun".to_string()),
                ("engine".to_string(), "Engine".to_string()),
                ("custom_1".to_string(), "Lost".to_string()),
            ]),
            engine_level: 0,
            armor_level: 0,
        };
        assert!((designer.cost(&design) - 600.0 * 1.125).abs() < 1e-9);
    }
}
