//! `focus_designs` out of a posted body: the tank, aircraft and ship designs of a plan.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::domain::plan_fields::{is_blank, whole_number};
use crate::domain::rules::MAX_UPGRADE_LEVEL;
use crate::domain::{Design, DesignKind, PlanFieldsError};

/// `{focus id: [{design, kind, name, chassis, modules, engine_level, armor_level}]}`, nothing posted
/// being none.
pub(crate) fn focus_designs(
    value: Option<&Value>,
) -> Result<BTreeMap<String, Vec<Design>>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(BTreeMap::new());
    }
    let Some(Value::Object(attached)) = value else {
        return Err(PlanFieldsError::DesignsNotAnObject);
    };
    attached
        .iter()
        .map(|(focus_id, designs)| {
            let Value::Array(designs) = designs else {
                return Err(PlanFieldsError::DesignsNotDesigns);
            };
            let designs = designs.iter().map(design).collect::<Result<_, _>>()?;
            Ok((focus_id.clone(), designs))
        })
        .collect()
}

/// One design: its id and chassis as non-empty text, its kind a tank when unsaid, its name as
/// text, its modules keyed by its kind's slots, its upgrade levels in the game's range.
fn design(value: &Value) -> Result<Design, PlanFieldsError> {
    let text = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
            .ok_or(PlanFieldsError::DesignsNotDesigns)
    };
    let level = |key: &str| {
        let level = value.get(key).map_or(Some(0), whole_number);
        match level {
            Some(level) if (0..=MAX_UPGRADE_LEVEL).contains(&level) => Ok(level),
            Some(_) => Err(PlanFieldsError::UpgradeOutOfRange),
            None => Err(PlanFieldsError::DesignsNotDesigns),
        }
    };
    let kind = kind(value.get("kind"))?;
    Ok(Design {
        design: text("design")?,
        kind,
        name: value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        chassis: text("chassis")?,
        modules: modules(value.get("modules"), kind)?,
        engine_level: level("engine_level")?,
        armor_level: level("armor_level")?,
    })
}

fn kind(value: Option<&Value>) -> Result<DesignKind, PlanFieldsError> {
    match value {
        None | Some(Value::Null) => Ok(DesignKind::Tank),
        Some(Value::String(kind)) => match kind.as_str() {
            "tank" => Ok(DesignKind::Tank),
            "aircraft" => Ok(DesignKind::Aircraft),
            "ship" => Ok(DesignKind::Ship),
            _ => Err(PlanFieldsError::UnknownDesignKind(kind.clone())),
        },
        Some(_) => Err(PlanFieldsError::DesignsNotDesigns),
    }
}

fn modules(
    value: Option<&Value>,
    kind: DesignKind,
) -> Result<BTreeMap<String, String>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(BTreeMap::new());
    }
    let Some(Value::Object(modules)) = value else {
        return Err(PlanFieldsError::DesignsNotDesigns);
    };
    modules
        .iter()
        .map(|(slot, module)| {
            let module = module
                .as_str()
                .filter(|module| !module.is_empty())
                .ok_or(PlanFieldsError::DesignsNotDesigns)?;
            if !kind.slots().contains(&slot.as_str()) {
                return Err(PlanFieldsError::UnknownDesignSlot(slot.clone()));
            }
            Ok((slot.clone(), module.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn read(value: Value) -> Result<BTreeMap<String, Vec<Design>>, PlanFieldsError> {
        focus_designs(Some(&value))
    }

    #[test]
    fn designs_are_read_by_focus_in_their_order() {
        let read = read(json!({"A": [
            {"design": "t1", "name": "Panzer III", "chassis": "Basic_Medium_Tank_Chassis",
             "modules": {"engine": "Gasoline_Engine", "special_1": "Basic_Radio"},
             "engine_level": 3, "armor_level": "2"},
            {"design": "t2", "chassis": "Basic_Light_Tank_Chassis"},
        ]}))
        .unwrap();
        assert_eq!(read["A"][0].name, "Panzer III");
        assert_eq!(read["A"][0].modules["special_1"], "Basic_Radio");
        assert_eq!(read["A"][0].engine_level, 3);
        assert_eq!(read["A"][0].armor_level, 2);
        assert_eq!(read["A"][1].name, "");
        assert!(read["A"][1].modules.is_empty());
        assert_eq!(read["A"][1].engine_level, 0);
    }

    #[test]
    fn nothing_posted_is_no_design() {
        assert!(focus_designs(None).unwrap().is_empty());
        assert!(read(json!({})).unwrap().is_empty());
    }

    #[test]
    fn focus_designs_must_be_an_object_of_lists_of_designs() {
        assert_eq!(
            read(json!(["t1"])),
            Err(PlanFieldsError::DesignsNotAnObject)
        );
        assert_eq!(
            read(json!({"A": "t1"})),
            Err(PlanFieldsError::DesignsNotDesigns)
        );
        assert_eq!(
            read(json!({"A": [{"design": "t1"}]})),
            Err(PlanFieldsError::DesignsNotDesigns)
        );
        assert_eq!(
            read(json!({"A": [{"design": "t1", "chassis": "C", "modules": {"engine": 3}}]})),
            Err(PlanFieldsError::DesignsNotDesigns)
        );
    }

    #[test]
    fn a_module_goes_into_a_slot_of_the_designer() {
        assert_eq!(
            read(json!({"A": [{"design": "t1", "chassis": "C", "modules": {"hood": "M"}}]})),
            Err(PlanFieldsError::UnknownDesignSlot("hood".to_string()))
        );
    }

    #[test]
    fn an_aircraft_keys_its_modules_by_the_aircraft_slots() {
        let designs = read(json!({"A": [
            {"design": "a1", "kind": "aircraft", "chassis": "Basic_Small_Airframe",
             "modules": {"weapon_1": "2x_Light_Machine_Gun", "engine": "1x_Engine_I"}},
        ]}))
        .unwrap();
        assert_eq!(designs["A"][0].kind, DesignKind::Aircraft);
        assert_eq!(designs["A"][0].modules["weapon_1"], "2x_Light_Machine_Gun");
        assert_eq!(
            read(
                json!({"A": [{"design": "a1", "kind": "aircraft", "chassis": "C",
                "modules": {"turret": "M"}}]})
            ),
            Err(PlanFieldsError::UnknownDesignSlot("turret".to_string()))
        );
        assert_eq!(
            read(json!({"A": [{"design": "b1", "kind": "boat", "chassis": "C"}]})),
            Err(PlanFieldsError::UnknownDesignKind("boat".to_string()))
        );
    }

    #[test]
    fn a_ship_keys_its_modules_by_the_ship_slots() {
        let designs = read(json!({"A": [
            {"design": "s1", "kind": "ship", "chassis": "1936_Destroyer",
             "modules": {"battery": "Light_Battery_I", "custom_2": "Depth_Charges_I"}},
        ]}))
        .unwrap();
        assert_eq!(designs["A"][0].kind, DesignKind::Ship);
        assert_eq!(designs["A"][0].modules["custom_2"], "Depth_Charges_I");
        assert_eq!(
            read(
                json!({"A": [{"design": "s1", "kind": "ship", "chassis": "C",
                "modules": {"weapon_1": "M"}}]})
            ),
            Err(PlanFieldsError::UnknownDesignSlot("weapon_1".to_string()))
        );
    }

    #[test]
    fn upgrades_run_from_zero_to_twenty() {
        let with = |level: i64| {
            read(json!({"A": [{"design": "t1", "chassis": "C", "engine_level": level}]}))
        };
        assert!(with(MAX_UPGRADE_LEVEL).is_ok());
        assert_eq!(
            with(MAX_UPGRADE_LEVEL + 1),
            Err(PlanFieldsError::UpgradeOutOfRange)
        );
        assert_eq!(with(-1), Err(PlanFieldsError::UpgradeOutOfRange));
    }
}
