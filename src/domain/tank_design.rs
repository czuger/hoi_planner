use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// What a production line's `equipment` starts with when it builds a design of the plan
/// rather than an item of the catalog: `design:t1`.
pub const DESIGN_PREFIX: &str = "design:";

/// The slots of a tank design, as a design's `modules` are keyed.
pub const DESIGN_SLOTS: [&str; 9] = [
    "weapon",
    "turret",
    "suspension",
    "armor",
    "engine",
    "special_1",
    "special_2",
    "special_3",
    "special_4",
];

/// A tank design of the plan, made on a focus and dated by it: a chassis, a module in each
/// slot it fills, and its engine and armor upgrades.
///
/// A record of intent like the rest of a plan: it is named and priced on the page, and a
/// production line can build it, but nothing here checks it against the game's rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TankDesign {
    /// The design's id in the plan (`t1`), which a production line names as `design:t1`.
    pub design: String,
    /// The name given to it.
    pub name: String,
    /// The id of the chassis, from the tank designer.
    pub chassis: String,
    /// `{slot: module id}` for the slots it fills, keyed by `DESIGN_SLOTS`.
    pub modules: BTreeMap<String, String>,
    /// The engine's upgrade level.
    pub engine_level: i64,
    /// The armor's upgrade level.
    pub armor_level: i64,
}

/// The design a production line's `equipment` names, if it names one.
pub fn design_of(equipment: &str) -> Option<&str> {
    equipment.strip_prefix(DESIGN_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_names_a_design_by_its_prefix() {
        assert_eq!(design_of("design:t1"), Some("t1"));
        assert_eq!(design_of("Basic_Medium_Tank_Chassis"), None);
    }
}
