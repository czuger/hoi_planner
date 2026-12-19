use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// What a production line's `equipment` starts with when it builds a design of the plan
/// rather than an item of the catalog: `design:t1`.
pub const DESIGN_PREFIX: &str = "design:";

/// The slots of a tank design, as a design's `modules` are keyed.
pub const TANK_SLOTS: [&str; 9] = [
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

/// The slots of an aircraft design, as many as the largest airframe has: an airframe uses the
/// first of its weapon and special slots, `weapon_1` being the main armament.
pub const AIRCRAFT_SLOTS: [&str; 13] = [
    "weapon_1",
    "weapon_2",
    "weapon_3",
    "weapon_4",
    "weapon_5",
    "engine",
    "special_1",
    "special_2",
    "special_3",
    "special_4",
    "special_5",
    "special_6",
    "special_7",
];

/// The slots of a ship design: the fixed slots of every class, of which a hull has its class's,
/// then as many custom slots as the largest hull has, of which a hull uses its first.
pub const SHIP_SLOTS: [&str; 17] = [
    "battery",
    "anti_air",
    "fire_control",
    "radar",
    "torpedo",
    "engine",
    "secondaries",
    "armor",
    "deck_1",
    "deck_2",
    "custom_1",
    "custom_2",
    "custom_3",
    "custom_4",
    "custom_5",
    "custom_6",
    "custom_7",
];

/// Which designer a design is made in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DesignKind {
    /// The tank designer: a chassis.
    #[default]
    Tank,
    /// The aircraft designer: an airframe.
    Aircraft,
    /// The ship designer: a hull.
    Ship,
}

impl DesignKind {
    /// The slots a design of this kind keys its modules by.
    pub fn slots(self) -> &'static [&'static str] {
        match self {
            DesignKind::Tank => &TANK_SLOTS,
            DesignKind::Aircraft => &AIRCRAFT_SLOTS,
            DesignKind::Ship => &SHIP_SLOTS,
        }
    }

    /// Whether this is the default kind, which a stored design leaves unsaid.
    pub fn is_tank(&self) -> bool {
        *self == DesignKind::Tank
    }
}

/// A design of the plan, made on a focus and dated by it: a tank on a chassis, an aircraft on
/// an airframe or a ship on a hull, a module in each slot it fills, and a tank's engine and armor upgrades.
///
/// A record of intent like the rest of a plan: it is named and priced on the page, and a
/// production line can build it, but nothing here checks it against the game's rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Design {
    /// The design's id in the plan (`t1`, `a1`, `s1`), which a production line names as `design:t1`.
    pub design: String,
    /// The designer it is made in, a tank when unsaid.
    #[serde(default, skip_serializing_if = "DesignKind::is_tank")]
    pub kind: DesignKind,
    /// The name given to it.
    pub name: String,
    /// The id of the chassis, of the airframe for an aircraft, of the hull for a ship.
    pub chassis: String,
    /// `{slot: module id}` for the slots it fills, keyed by its kind's slots.
    pub modules: BTreeMap<String, String>,
    /// The engine's upgrade level, a tank's only.
    #[serde(default)]
    pub engine_level: i64,
    /// The armor's upgrade level, a tank's only.
    #[serde(default)]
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

    #[test]
    fn a_tank_leaves_its_kind_unsaid() {
        let design = Design {
            design: "t1".to_string(),
            kind: DesignKind::Tank,
            name: String::new(),
            chassis: "c".to_string(),
            modules: BTreeMap::new(),
            engine_level: 0,
            armor_level: 0,
        };
        let json = serde_json::to_value(&design).unwrap();
        assert!(json.get("kind").is_none());
        let plane = Design {
            kind: DesignKind::Aircraft,
            ..design
        };
        assert_eq!(serde_json::to_value(&plane).unwrap()["kind"], "aircraft");
    }
}
