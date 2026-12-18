//! `focus_construction` out of a posted body: the construction projects of a plan.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::domain::plan_fields::{is_blank, whole_number};
use crate::domain::rules::{MAX_PROJECT_FACTORIES, MAX_PROJECT_LEVELS};
use crate::domain::{ConstructionProject, PlanFieldsError};

/// `{focus id: [{project, building, state, levels, factories}]}`, nothing posted being none.
pub(crate) fn focus_construction(
    value: Option<&Value>,
) -> Result<BTreeMap<String, Vec<ConstructionProject>>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(BTreeMap::new());
    }
    let Some(Value::Object(attached)) = value else {
        return Err(PlanFieldsError::ConstructionNotAnObject);
    };
    attached
        .iter()
        .map(|(focus_id, projects)| {
            let Value::Array(projects) = projects else {
                return Err(PlanFieldsError::ConstructionNotProjects);
            };
            let projects = projects
                .iter()
                .map(construction_project)
                .collect::<Result<_, _>>()?;
            Ok((focus_id.clone(), projects))
        })
        .collect()
}

/// One project: its id, building and state as non-empty text, its levels and factories in
/// the game's range.
fn construction_project(value: &Value) -> Result<ConstructionProject, PlanFieldsError> {
    let text = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
            .ok_or(PlanFieldsError::ConstructionNotProjects)
    };
    let number = |key: &str| {
        value
            .get(key)
            .and_then(whole_number)
            .ok_or(PlanFieldsError::ConstructionNotProjects)
    };
    let factories = number("factories")?;
    if !(0..=MAX_PROJECT_FACTORIES).contains(&factories) {
        return Err(PlanFieldsError::ProjectFactoriesOutOfRange);
    }
    let levels = number("levels")?;
    if !(1..=MAX_PROJECT_LEVELS).contains(&levels) {
        return Err(PlanFieldsError::ProjectLevelsOutOfRange);
    }
    Ok(ConstructionProject {
        project: text("project")?,
        building: text("building")?,
        state: text("state")?,
        levels,
        factories,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn read(value: Value) -> Result<BTreeMap<String, Vec<ConstructionProject>>, PlanFieldsError> {
        focus_construction(Some(&value))
    }

    fn project(factories: Value, levels: Value) -> Value {
        json!({"A": [{
            "project": "c1", "building": "Civilian_factory", "state": "42",
            "levels": levels, "factories": factories,
        }]})
    }

    #[test]
    fn projects_are_read_by_focus_in_their_order() {
        let read = read(json!({"A": [
            {"project": "c1", "building": "Civilian_factory", "state": "42", "levels": 3, "factories": 15},
            {"project": "c2", "building": "Infrastructure", "state": "51", "levels": "1", "factories": 0},
        ]}))
        .unwrap();
        assert_eq!(
            read["A"][0],
            ConstructionProject {
                project: "c1".to_string(),
                building: "Civilian_factory".to_string(),
                state: "42".to_string(),
                levels: 3,
                factories: 15,
            }
        );
        assert_eq!(read["A"][1].levels, 1);
        assert_eq!(read["A"][1].factories, 0);
    }

    #[test]
    fn nothing_posted_is_no_project() {
        assert!(focus_construction(None).unwrap().is_empty());
        assert!(read(json!({})).unwrap().is_empty());
    }

    #[test]
    fn focus_construction_must_be_an_object_of_lists_of_projects() {
        assert_eq!(
            read(json!(["c1"])),
            Err(PlanFieldsError::ConstructionNotAnObject)
        );
        assert_eq!(
            read(json!({"A": "c1"})),
            Err(PlanFieldsError::ConstructionNotProjects)
        );
        assert_eq!(
            read(
                json!({"A": [{"project": "c1", "building": "Civilian_factory", "levels": 1, "factories": 2}]})
            ),
            Err(PlanFieldsError::ConstructionNotProjects)
        );
        assert_eq!(
            read(
                json!({"A": [{"project": "", "building": "Civilian_factory", "state": "42", "levels": 1, "factories": 2}]})
            ),
            Err(PlanFieldsError::ConstructionNotProjects)
        );
    }

    #[test]
    fn a_project_takes_up_to_fifteen_factories_and_at_least_one_level() {
        assert_eq!(
            read(project(json!(MAX_PROJECT_FACTORIES + 1), json!(1))),
            Err(PlanFieldsError::ProjectFactoriesOutOfRange)
        );
        assert_eq!(
            read(project(json!(-1), json!(1))),
            Err(PlanFieldsError::ProjectFactoriesOutOfRange)
        );
        assert_eq!(
            read(project(json!(5), json!(0))),
            Err(PlanFieldsError::ProjectLevelsOutOfRange)
        );
        assert_eq!(
            read(project(json!(5), json!(MAX_PROJECT_LEVELS + 1))),
            Err(PlanFieldsError::ProjectLevelsOutOfRange)
        );
    }
}
