use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::domain::{Design, TankChassis, TankModule, TankSlot, TankUpgrade};

/// The tank designer: the chassis, the modules and the upgrades a design is made of, in page
/// order, as `data/tank_designer.json` holds them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TankDesigner {
    /// The tank chassis.
    pub chassis: Vec<TankChassis>,
    /// The modules of every slot.
    pub modules: Vec<TankModule>,
    /// The engine and armor upgrades.
    pub upgrades: Vec<TankUpgrade>,
    #[serde(skip)]
    chassis_by_id: HashMap<String, usize>,
    #[serde(skip)]
    modules_by_id: HashMap<String, usize>,
}

impl TankDesigner {
    /// Builds the lookups, the chassis and the modules sorted by their place on the page.
    pub fn new(
        mut chassis: Vec<TankChassis>,
        mut modules: Vec<TankModule>,
        upgrades: Vec<TankUpgrade>,
    ) -> TankDesigner {
        chassis.sort_by_key(|entry| entry.position);
        modules.sort_by_key(|entry| entry.position);
        let chassis_by_id = index(chassis.iter().map(|entry| &entry.id));
        let modules_by_id = index(modules.iter().map(|entry| &entry.id));
        TankDesigner {
            chassis,
            modules,
            upgrades,
            chassis_by_id,
            modules_by_id,
        }
    }

    /// The chassis with this id, if the designer has it.
    pub fn chassis(&self, chassis_id: &str) -> Option<&TankChassis> {
        self.chassis_by_id
            .get(chassis_id)
            .and_then(|&at| self.chassis.get(at))
    }

    /// The module with this id, if the designer has it.
    pub fn module(&self, module_id: &str) -> Option<&TankModule> {
        self.modules_by_id
            .get(module_id)
            .and_then(|&at| self.modules.get(at))
    }

    /// What a design costs to produce: its chassis, its modules and its upgrade levels added
    /// up, then changed by the modules' percents. The same sum as `costOf` in
    /// `static/designs.js`: change one and change the other.
    pub fn cost(&self, design: &Design) -> f64 {
        let modules: Vec<&TankModule> = design
            .modules
            .values()
            .filter_map(|id| self.module(id))
            .collect();
        let flat = self.chassis(&design.chassis).map_or(0.0, |c| c.cost)
            + modules.iter().map(|m| m.cost).sum::<f64>()
            + self.level_cost(TankSlot::Engine) * design.engine_level as f64
            + self.level_cost(TankSlot::Armor) * design.armor_level as f64;
        let percent: f64 = modules.iter().map(|m| m.cost_percent).sum();
        flat * (1.0 + percent / 100.0)
    }

    fn level_cost(&self, slot: TankSlot) -> f64 {
        self.upgrades
            .iter()
            .find(|upgrade| upgrade.slot == slot)
            .map_or(0.0, |upgrade| upgrade.cost_per_level)
    }

    /// Whether there is nothing to design with.
    pub fn is_empty(&self) -> bool {
        self.chassis.is_empty() || self.modules.is_empty()
    }
}

fn index<'a>(ids: impl Iterator<Item = &'a String>) -> HashMap<String, usize> {
    ids.enumerate().map(|(at, id)| (id.clone(), at)).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::domain::{DesignKind, TankChassis, UpgradeTier};

    fn module(id: &str, position: i64) -> TankModule {
        TankModule {
            id: id.to_string(),
            name: id.replace('_', " "),
            icon: String::new(),
            icon_page: String::new(),
            slot: TankSlot::Engine,
            family: String::new(),
            chassis: Vec::new(),
            size: String::new(),
            cost: 1.0,
            cost_percent: 0.0,
            default: false,
            requires: Vec::new(),
            special_project: String::new(),
            position,
        }
    }

    #[test]
    fn modules_are_found_by_id_in_page_order() {
        let designer = TankDesigner::new(
            Vec::new(),
            vec![module("Diesel_Engine", 2), module("Gasoline_Engine", 1)],
            Vec::new(),
        );
        assert_eq!(designer.modules[0].id, "Gasoline_Engine");
        assert_eq!(designer.module("Diesel_Engine").unwrap().position, 2);
        assert!(designer.module("Nope").is_none());
        assert!(designer.is_empty());
    }

    #[test]
    fn a_design_costs_its_parts_and_levels_changed_by_the_percents() {
        let chassis = TankChassis {
            id: "C".to_string(),
            name: "C".to_string(),
            icon: String::new(),
            icon_page: String::new(),
            kind: "Medium".to_string(),
            cost: 4.0,
            requires: Vec::new(),
            position: 0,
        };
        let mut cast = module("Cast_Armor", 1);
        cast.cost = 0.0;
        cast.cost_percent = 20.0;
        let upgrade = |slot, cost_per_level| TankUpgrade {
            slot,
            cost_per_level,
            tiers: vec![UpgradeTier {
                up_to: 20,
                requires: Vec::new(),
            }],
        };
        let designer = TankDesigner::new(
            vec![chassis],
            vec![module("Gasoline_Engine", 0), cast],
            vec![
                upgrade(TankSlot::Engine, 0.1),
                upgrade(TankSlot::Armor, 0.2),
            ],
        );
        let design = Design {
            design: "t1".to_string(),
            kind: DesignKind::Tank,
            name: String::new(),
            chassis: "C".to_string(),
            modules: BTreeMap::from([
                ("engine".to_string(), "Gasoline_Engine".to_string()),
                ("armor".to_string(), "Cast_Armor".to_string()),
                ("special_1".to_string(), "Lost".to_string()),
            ]),
            engine_level: 5,
            armor_level: 5,
        };
        // (4 + 1 + 0.5 + 1) × 1.2
        assert!((designer.cost(&design) - 7.8).abs() < 1e-9);
    }
}
