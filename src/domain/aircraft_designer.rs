use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::domain::{AirModule, Airframe, Design};

/// The aircraft designer: the airframes and the modules a design is made of, in page order, as
/// `data/aircraft_designer.json` holds them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AircraftDesigner {
    /// The airframes the designer takes.
    pub airframes: Vec<Airframe>,
    /// The modules of every slot.
    pub modules: Vec<AirModule>,
    #[serde(skip)]
    airframes_by_id: HashMap<String, usize>,
    #[serde(skip)]
    modules_by_id: HashMap<String, usize>,
}

impl AircraftDesigner {
    /// Builds the lookups, the airframes and the modules sorted by their place on the page.
    pub fn new(mut airframes: Vec<Airframe>, mut modules: Vec<AirModule>) -> AircraftDesigner {
        airframes.sort_by_key(|entry| entry.position);
        modules.sort_by_key(|entry| entry.position);
        let airframes_by_id = index(airframes.iter().map(|entry| &entry.id));
        let modules_by_id = index(modules.iter().map(|entry| &entry.id));
        AircraftDesigner {
            airframes,
            modules,
            airframes_by_id,
            modules_by_id,
        }
    }

    /// The airframe with this id, if the designer has it.
    pub fn airframe(&self, airframe_id: &str) -> Option<&Airframe> {
        self.airframes_by_id
            .get(airframe_id)
            .and_then(|&at| self.airframes.get(at))
    }

    /// The module with this id, if the designer has it.
    pub fn module(&self, module_id: &str) -> Option<&AirModule> {
        self.modules_by_id
            .get(module_id)
            .and_then(|&at| self.modules.get(at))
    }

    /// What a design costs to produce: its airframe and its modules added up, then changed by
    /// the modules' percents. The same sum as `costOf` in `static/designs.js`: change one and
    /// change the other.
    pub fn cost(&self, design: &Design) -> f64 {
        let modules: Vec<&AirModule> = design
            .modules
            .values()
            .filter_map(|id| self.module(id))
            .collect();
        let flat = self.airframe(&design.chassis).map_or(0.0, |a| a.cost)
            + modules.iter().map(|m| m.cost).sum::<f64>();
        let percent: f64 = modules.iter().map(|m| m.cost_percent).sum();
        flat * (1.0 + percent / 100.0)
    }

    /// Whether there is nothing to design with.
    pub fn is_empty(&self) -> bool {
        self.airframes.is_empty() || self.modules.is_empty()
    }
}

fn index<'a>(ids: impl Iterator<Item = &'a String>) -> HashMap<String, usize> {
    ids.enumerate().map(|(at, id)| (id.clone(), at)).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::domain::{AirSlot, DesignKind};

    fn module(id: &str, cost: f64, cost_percent: f64) -> AirModule {
        AirModule {
            id: id.to_string(),
            name: id.to_string(),
            icon: String::new(),
            icon_page: String::new(),
            slot: AirSlot::Special,
            family: String::new(),
            frames: Vec::new(),
            main: false,
            unique: String::new(),
            cost,
            cost_percent,
            weight: 0.0,
            thrust: 0.0,
            requires: Vec::new(),
            special_project: String::new(),
            position: 0,
        }
    }

    #[test]
    fn a_design_costs_its_airframe_and_modules_changed_by_their_percents() {
        let airframe = Airframe {
            id: "F".to_string(),
            name: "F".to_string(),
            icon: String::new(),
            icon_page: String::new(),
            size: "Small".to_string(),
            carrier: false,
            supersonic: false,
            cost: 5.0,
            weight: 4.0,
            weapon_slots: 2,
            special_slots: 3,
            requires: Vec::new(),
            special_project: String::new(),
            position: 0,
        };
        let designer = AircraftDesigner::new(
            vec![airframe],
            vec![module("Engine", 14.0, 0.0), module("Cheap", 0.0, -7.5)],
        );
        let design = Design {
            design: "a1".to_string(),
            kind: DesignKind::Aircraft,
            name: String::new(),
            chassis: "F".to_string(),
            modules: BTreeMap::from([
                ("engine".to_string(), "Engine".to_string()),
                ("special_1".to_string(), "Cheap".to_string()),
                ("special_2".to_string(), "Lost".to_string()),
            ]),
            engine_level: 0,
            armor_level: 0,
        };
        assert!((designer.cost(&design) - 19.0 * 0.925).abs() < 1e-9);
    }
}
