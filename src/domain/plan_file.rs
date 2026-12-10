use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Map, Value};
use thiserror::Error;

use crate::domain::{
    Catalogs, DoctrineCatalog, EquipmentCatalog, EventKind, GameEventCatalog, PlanFields,
    ProductionLine, StaffCatalog, TechnologyCatalog, parse_start, schedule,
};

/// The format name an exported file declares, the only thing telling it from any other JSON.
pub const FILE_FORMAT: &str = "hoi4-planner-plan";

/// What a future change to these fields would raise, so that an older planner refuses a file
/// it would misread.
pub const VERSION: u64 = 7;

/// The plan fields of a file; the rest of it is the envelope and the readable echo.
const PLAN_KEYS: [&str; 13] = [
    "name",
    "focus_ids",
    "start_date",
    "days_per_focus",
    "focus_days",
    "focus_technologies",
    "focus_staff",
    "focus_comments",
    "technology_designers",
    "focus_production",
    "focus_doctrines",
    "focus_events",
    "event_options",
];

/// Why a JSON document is not a plan file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PlanFileError {
    /// The document is not an object.
    #[error("Un fichier de plan contient un objet JSON.")]
    NotAnObject,
    /// The envelope does not name our format.
    #[error("Ce fichier n'est pas un export {FILE_FORMAT}.")]
    WrongFormat,
    /// The envelope has no usable version.
    #[error("Ce fichier n'indique pas sa version.")]
    NoVersion,
    /// The file comes from a newer planner.
    #[error(
        "Ce fichier est en version {0}, et ce planificateur lit jusqu'à la version {VERSION}. Exportez-le de nouveau depuis un planificateur plus ancien, ou mettez celui-ci à jour."
    )]
    TooNew(u64),
}

/// One focus as the file spells it out for whoever opens it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoRow {
    /// Its place in the plan.
    pub position: i64,
    /// The focus id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it costs.
    pub days: i64,
    /// `YYYY-MM-DD`.
    pub completes_on: String,
    /// The technologies attached to it, which complete on the same date.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub technologies: Vec<EchoTechnology>,
    /// The staff hired with it, from the same date.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub staff: Vec<EchoStaff>,
    /// The comments written on its line.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<String>,
    /// The production lines set from its date.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub production: Vec<EchoProduction>,
    /// The doctrines picked from its date.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub doctrines: Vec<EchoDoctrine>,
    /// The events and decisions meant to come from its date.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<EchoEvent>,
}

/// One doctrine as the file spells it out next to its focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoDoctrine {
    /// The doctrine id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its folder: `Terre`, `Mer` or `Air`.
    pub folder: String,
    /// The track of a subdoctrine; none for a grand doctrine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
}

/// One event or decision as the file spells it out next to its focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoEvent {
    /// The event or decision id.
    pub id: String,
    /// Its title.
    pub name: String,
    /// An event or a decision.
    pub kind: EventKind,
    /// The words of the option an event is meant to take, when one is chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
}

/// One production line as the file spells it out next to its focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoProduction {
    /// The item's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// How many factories, or dockyards for a hull, are set on it.
    pub factories: i64,
    /// Whether they are dockyards.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub naval: bool,
    /// The name of the designer running it, when one is chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub designer: Option<String>,
}

/// One technology as the file spells it out next to its focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoTechnology {
    /// The technology id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The name of the designer it is meant for, when it is tagged with one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub designer: Option<String>,
}

/// One member of staff as the file spells it out next to its focus: who, and in which post.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoStaff {
    /// The staff id.
    pub id: String,
    /// The name.
    pub name: String,
    /// The table it comes from, which is the post it fills.
    pub post: String,
}

/// A plan as an exported file: the plan's own fields in an envelope, plus a readable echo.
///
/// Nothing of the database travels and nothing is stamped, so exporting one plan twice gives
/// the same bytes, which lets a plan be diffed or kept in git. An import ignores the echo:
/// the order is the plan, and `schedule` makes those dates again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanFile {
    /// Always `FILE_FORMAT`.
    pub format: &'static str,
    /// Always `VERSION`.
    pub version: u64,
    /// The name it was exported under.
    pub name: Option<String>,
    /// Focus ids, in order.
    pub focus_ids: Vec<String>,
    /// The date as posted.
    pub start_date: Option<String>,
    /// What an unmarked focus costs.
    pub days_per_focus: i64,
    /// `{focus id: days}` for the focuses that differ.
    pub focus_days: BTreeMap<String, i64>,
    /// `{focus id: [technology ids]}`.
    pub focus_technologies: BTreeMap<String, Vec<String>>,
    /// `{focus id: [staff ids]}`.
    pub focus_staff: BTreeMap<String, Vec<String>>,
    /// `{focus id: [text]}`.
    pub focus_comments: BTreeMap<String, Vec<String>>,
    /// `{technology id: staff id}`.
    pub technology_designers: BTreeMap<String, String>,
    /// `{focus id: [production lines]}`.
    pub focus_production: BTreeMap<String, Vec<ProductionLine>>,
    /// `{focus id: [doctrine ids]}`.
    pub focus_doctrines: BTreeMap<String, Vec<String>>,
    /// `{focus id: [event or decision ids]}`.
    pub focus_events: BTreeMap<String, Vec<String>>,
    /// `{event id: option}`.
    pub event_options: BTreeMap<String, i64>,
    /// The readable echo: each focus's name, term, completion date, technologies, staff,
    /// comments, production lines, doctrines, events and decisions.
    pub focuses: Vec<EchoRow>,
}

impl PlanFile {
    /// One plan as the file an export writes; the catalogs only feed the echo.
    pub fn new(name: Option<String>, fields: PlanFields, catalogs: &Catalogs) -> PlanFile {
        let rows = schedule(
            &fields.focus_ids,
            &catalogs.focuses,
            parse_start(fields.start_date.as_deref()),
            fields.days_per_focus,
            &fields.focus_days,
        );
        let focuses = rows
            .into_iter()
            .map(|row| {
                let id = &row.focus.id;
                EchoRow {
                    technologies: echo_technologies(
                        fields.focus_technologies.get(id),
                        &fields.technology_designers,
                        &catalogs.technologies,
                        &catalogs.staff,
                    ),
                    staff: echo_staff(fields.focus_staff.get(id), &catalogs.staff),
                    comments: fields.focus_comments.get(id).cloned().unwrap_or_default(),
                    production: echo_production(
                        fields.focus_production.get(id),
                        &catalogs.equipment,
                        &catalogs.staff,
                    ),
                    doctrines: echo_doctrines(fields.focus_doctrines.get(id), &catalogs.doctrines),
                    events: echo_events(
                        fields.focus_events.get(id),
                        &fields.event_options,
                        &catalogs.events,
                    ),
                    position: row.plan_position,
                    id: row.focus.id,
                    name: row.focus.name,
                    days: row.days,
                    completes_on: row.completes_on,
                }
            })
            .collect();
        PlanFile {
            format: FILE_FORMAT,
            version: VERSION,
            name,
            focus_ids: fields.focus_ids,
            start_date: fields.start_date,
            days_per_focus: fields.days_per_focus,
            focus_days: fields.focus_days,
            focus_technologies: fields.focus_technologies,
            focus_staff: fields.focus_staff,
            focus_comments: fields.focus_comments,
            technology_designers: fields.technology_designers,
            focus_production: fields.focus_production,
            focus_doctrines: fields.focus_doctrines,
            focus_events: fields.focus_events,
            event_options: fields.event_options,
            focuses,
        }
    }
}

/// A focus's doctrines by name, leaving out the ids the catalog has lost.
fn echo_doctrines(
    attached: Option<&Vec<String>>,
    doctrines: &DoctrineCatalog,
) -> Vec<EchoDoctrine> {
    attached
        .into_iter()
        .flatten()
        .filter_map(|id| doctrines.get(id))
        .map(|doctrine| EchoDoctrine {
            id: doctrine.id.clone(),
            name: doctrine.name.clone(),
            folder: doctrine.folder.clone(),
            track: doctrine.track.clone(),
        })
        .collect()
}

/// A focus's events and decisions by name, each event with the words of its chosen option,
/// leaving out the ids the catalog has lost and an option the event does not have.
fn echo_events(
    attached: Option<&Vec<String>>,
    options: &BTreeMap<String, i64>,
    events: &GameEventCatalog,
) -> Vec<EchoEvent> {
    attached
        .into_iter()
        .flatten()
        .filter_map(|id| events.get(id))
        .map(|event| EchoEvent {
            id: event.id.clone(),
            name: event.name.clone(),
            kind: event.kind,
            option: options
                .get(&event.id)
                .and_then(|place| usize::try_from(*place).ok())
                .and_then(|place| event.options.get(place))
                .cloned(),
        })
        .collect()
}

/// A focus's technologies by name, each with its designer's, leaving out the ids the catalogs
/// have lost.
fn echo_technologies(
    attached: Option<&Vec<String>>,
    designers: &BTreeMap<String, String>,
    technologies: &TechnologyCatalog,
    staff: &StaffCatalog,
) -> Vec<EchoTechnology> {
    attached
        .into_iter()
        .flatten()
        .filter_map(|id| technologies.get(id))
        .map(|technology| EchoTechnology {
            id: technology.id.clone(),
            name: technology.name.clone(),
            designer: designers
                .get(&technology.id)
                .and_then(|designer| staff.get(designer))
                .map(|designer| designer.name.clone()),
        })
        .collect()
}

/// A focus's production lines by name, leaving out the items the catalog has lost.
fn echo_production(
    lines: Option<&Vec<ProductionLine>>,
    equipment: &EquipmentCatalog,
    staff: &StaffCatalog,
) -> Vec<EchoProduction> {
    lines
        .into_iter()
        .flatten()
        .filter_map(|line| Some((line, equipment.get(&line.equipment)?)))
        .map(|(line, item)| EchoProduction {
            id: item.id.clone(),
            name: item.name.clone(),
            factories: line.factories,
            naval: item.naval,
            designer: line
                .designer
                .as_deref()
                .and_then(|designer| staff.get(designer))
                .map(|designer| designer.name.clone()),
        })
        .collect()
}

/// A focus's staff by name and post, leaving out the ids the catalog has lost and the designers
/// an older plan hired, as no line hires them now.
fn echo_staff(attached: Option<&Vec<String>>, staff: &StaffCatalog) -> Vec<EchoStaff> {
    attached
        .into_iter()
        .flatten()
        .filter_map(|id| staff.get(id))
        .filter(|member| !member.is_designer())
        .map(|member| EchoStaff {
            id: member.id.clone(),
            name: member.name.clone(),
            post: member.section.clone(),
        })
        .collect()
}

/// The plan inside a file's JSON, its values as they came.
///
/// This is the envelope's check only: what a plan may hold is `PlanFields::from_json`, so
/// there is one definition of that and not a second one for files.
///
/// # Errors
/// Returns the sentence saying why this document is not a file this planner can read.
pub fn read_plan_file(data: &Value) -> Result<Value, PlanFileError> {
    let Value::Object(file) = data else {
        return Err(PlanFileError::NotAnObject);
    };
    if file.get("format").and_then(Value::as_str) != Some(FILE_FORMAT) {
        return Err(PlanFileError::WrongFormat);
    }
    let version = file
        .get("version")
        .and_then(Value::as_u64)
        .filter(|version| *version >= 1)
        .ok_or(PlanFileError::NoVersion)?;
    if version > VERSION {
        return Err(PlanFileError::TooNew(version));
    }
    let plan: Map<String, Value> = PLAN_KEYS
        .iter()
        .filter_map(|key| Some((key.to_string(), file.get(*key)?.clone())))
        .collect();
    Ok(Value::Object(plan))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::domain::{Catalog, Doctrine, Equipment, Focus, GameEvent, StaffMember, Technology};

    fn catalog() -> Catalog {
        let focus = |id: &str, name: &str| Focus {
            id: id.to_string(),
            name: name.to_string(),
            icon: String::new(),
            icon_page: String::new(),
            section: "S".to_string(),
            position: 0,
            requires: Vec::new(),
            excludes: Vec::new(),
        };
        Catalog::new(vec![
            focus("Rhineland", "Remilitarize the Rhineland"),
            focus("Anschluss", "Anschluss"),
        ])
    }

    fn technology_catalog() -> TechnologyCatalog {
        TechnologyCatalog::new(vec![Technology {
            id: "Construction_I".to_string(),
            name: "Construction I".to_string(),
            icon: String::new(),
            icon_page: String::new(),
            domain: "Industrie".to_string(),
            section: "Construction".to_string(),
            position: 0,
            year: Some(1936),
            base_days: Some(220),
            requires: Vec::new(),
            excludes: Vec::new(),
        }])
    }

    fn staff_catalog() -> StaffCatalog {
        let member = |id: &str, name: &str, section: &str| StaffMember {
            id: id.to_string(),
            name: name.to_string(),
            icon: String::new(),
            icon_page: String::new(),
            section: section.to_string(),
            position: 0,
            requires: Vec::new(),
            excludes: Vec::new(),
        };
        StaffCatalog::new(vec![
            member("Heinz_Guderian__Theorists", "Heinz Guderian", "Theorists"),
            member("Porsche", "Porsche", "Tank designers"),
        ])
    }

    fn equipment() -> EquipmentCatalog {
        let item = |id: &str, name: &str, naval: bool| Equipment {
            id: id.to_string(),
            name: name.to_string(),
            icon: String::new(),
            icon_page: String::new(),
            technology: "Construction_I".to_string(),
            domain: "Infanterie".to_string(),
            cost: 0.5,
            naval,
            position: 0,
        };
        EquipmentCatalog::new(vec![
            item("Weapons_I", "Weapons I", false),
            item("1936_Destroyer", "1936 Destroyer", true),
        ])
    }

    fn line(equipment: &str, factories: i64, designer: Option<&str>) -> ProductionLine {
        ProductionLine {
            equipment: equipment.to_string(),
            factories,
            designer: designer.map(ToString::to_string),
        }
    }

    fn doctrines() -> DoctrineCatalog {
        DoctrineCatalog::new(vec![Doctrine {
            id: "Wolfpacks".to_string(),
            name: "Wolfpacks".to_string(),
            icon: String::new(),
            icon_page: String::new(),
            folder: "Mer".to_string(),
            track: Some("Submarines".to_string()),
            effects: Vec::new(),
            milestones: Vec::new(),
            restricted_to: None,
            starting: false,
            position: 0,
        }])
    }

    fn events() -> GameEventCatalog {
        let event = |id: &str, name: &str, kind: EventKind, options: &[&str]| GameEvent {
            id: id.to_string(),
            name: name.to_string(),
            kind,
            section: "S".to_string(),
            icon: String::new(),
            options: options.iter().map(ToString::to_string).collect(),
            cost: None,
            requires: Vec::new(),
            position: 0,
        };
        GameEventCatalog::new(vec![
            event("germany.4", "Anschluss", EventKind::Event, &["Yes", "No"]),
            event("GER_norwegen", "Norwegen", EventKind::Decision, &[]),
        ])
    }

    fn file_of(name: Option<String>, plan: PlanFields, catalog: &Catalog) -> PlanFile {
        let catalogs = Catalogs {
            focuses: catalog.clone(),
            technologies: technology_catalog(),
            staff: staff_catalog(),
            equipment: equipment(),
            doctrines: doctrines(),
            events: events(),
        };
        PlanFile::new(name, plan, &catalogs)
    }

    fn fields(focus_ids: &[&str]) -> PlanFields {
        PlanFields {
            focus_ids: focus_ids.iter().map(ToString::to_string).collect(),
            start_date: Some("1936-01-01".to_string()),
            days_per_focus: 35,
            focus_days: BTreeMap::from([("Anschluss".to_string(), 70)]),
            ..PlanFields::empty()
        }
    }

    fn exported() -> PlanFile {
        file_of(
            Some("Barbarossa rush".to_string()),
            fields(&["Rhineland", "Anschluss"]),
            &catalog(),
        )
    }

    fn exported_json() -> Value {
        serde_json::to_value(exported()).unwrap()
    }

    #[test]
    fn the_file_says_what_it_is_and_carries_the_whole_plan() {
        let file = exported_json();
        assert_eq!(file["format"], FILE_FORMAT);
        assert_eq!(file["version"], VERSION);
        assert_eq!(file["name"], "Barbarossa rush");
        assert_eq!(file["focus_ids"], json!(["Rhineland", "Anschluss"]));
        assert_eq!(file["start_date"], "1936-01-01");
        assert_eq!(file["days_per_focus"], 35);
        assert_eq!(file["focus_days"], json!({"Anschluss": 70}));
    }

    #[test]
    fn the_echo_names_and_dates_every_focus() {
        assert_eq!(
            exported_json()["focuses"],
            json!([
                {"position": 1, "id": "Rhineland", "name": "Remilitarize the Rhineland",
                 "days": 35, "completes_on": "1936-02-05"},
                {"position": 2, "id": "Anschluss", "name": "Anschluss",
                 "days": 70, "completes_on": "1936-04-15"},
            ])
        );
    }

    #[test]
    fn the_echo_is_dated_from_the_plans_own_start() {
        let mut plan = fields(&["Rhineland"]);
        plan.start_date = Some("1937-06-01".to_string());
        let file = file_of(None, plan, &catalog());
        assert_eq!(file.focuses[0].completes_on, "1937-07-06");
    }

    #[test]
    fn a_focus_the_catalog_lost_is_left_out_of_the_echo_but_kept_in_the_plan() {
        let file = file_of(None, fields(&["Rhineland", "Gone"]), &catalog());
        assert_eq!(file.focus_ids, ["Rhineland", "Gone"]);
        assert_eq!(file.focuses.len(), 1);
        assert_eq!(file.focuses[0].id, "Rhineland");
    }

    #[test]
    fn the_plan_travels_without_a_catalog_to_name_it() {
        let file = file_of(None, fields(&["Rhineland"]), &Catalog::default());
        assert_eq!(file.focus_ids, ["Rhineland"]);
        assert!(file.focuses.is_empty());
    }

    #[test]
    fn nothing_of_the_database_travels() {
        let file = exported_json();
        for key in ["id", "created_at", "updated_at"] {
            assert!(file.get(key).is_none());
        }
    }

    #[test]
    fn exporting_the_same_plan_twice_gives_the_same_bytes() {
        assert_eq!(
            serde_json::to_string_pretty(&exported()).unwrap(),
            serde_json::to_string_pretty(&exported()).unwrap()
        );
    }

    #[test]
    fn what_was_written_is_what_is_read_back() {
        assert_eq!(
            read_plan_file(&exported_json()).unwrap(),
            json!({
                "name": "Barbarossa rush",
                "focus_ids": ["Rhineland", "Anschluss"],
                "start_date": "1936-01-01",
                "days_per_focus": 35,
                "focus_days": {"Anschluss": 70},
                "focus_technologies": {},
                "focus_staff": {},
                "focus_comments": {},
                "technology_designers": {},
                "focus_production": {},
                "focus_doctrines": {},
                "focus_events": {},
                "event_options": {},
            })
        );
    }

    #[test]
    fn the_echo_names_doctrines_events_and_options_and_leaves_out_lost_ones() {
        let mut plan = fields(&["Rhineland"]);
        plan.focus_doctrines = BTreeMap::from([(
            "Rhineland".to_string(),
            vec!["Gone".to_string(), "Wolfpacks".to_string()],
        )]);
        plan.focus_events = BTreeMap::from([(
            "Rhineland".to_string(),
            vec![
                "germany.4".to_string(),
                "Gone".to_string(),
                "GER_norwegen".to_string(),
            ],
        )]);
        plan.event_options = BTreeMap::from([
            ("germany.4".to_string(), 1),
            ("GER_norwegen".to_string(), 3),
        ]);
        let file = serde_json::to_value(file_of(None, plan, &catalog())).unwrap();

        assert_eq!(
            file["focuses"][0]["doctrines"],
            json!([{"id": "Wolfpacks", "name": "Wolfpacks", "folder": "Mer", "track": "Submarines"}])
        );
        assert_eq!(
            file["focuses"][0]["events"],
            json!([
                {"id": "germany.4", "name": "Anschluss", "kind": "event", "option": "No"},
                {"id": "GER_norwegen", "name": "Norwegen", "kind": "decision"},
            ])
        );
        assert_eq!(
            file["event_options"],
            json!({"germany.4": 1, "GER_norwegen": 3})
        );
    }

    #[test]
    fn a_file_from_before_doctrines_and_events_is_still_read() {
        let read = read_plan_file(&json!({
            "format": FILE_FORMAT, "version": 6, "focus_ids": ["Rhineland"],
            "focus_production": {"Rhineland": [{"equipment": "Truck", "factories": 2}]},
        }))
        .unwrap();
        assert_eq!(read["focus_ids"], json!(["Rhineland"]));
        assert!(read.get("focus_doctrines").is_none());
        assert!(read.get("focus_events").is_none());
    }

    #[test]
    fn the_echo_names_each_focuss_production_lines_and_leaves_out_lost_ones() {
        let mut plan = fields(&["Rhineland"]);
        plan.focus_production = BTreeMap::from([(
            "Rhineland".to_string(),
            vec![
                line("Weapons_I", 10, Some("Porsche")),
                line("Gone", 2, None),
                line("1936_Destroyer", 3, None),
            ],
        )]);
        let file = serde_json::to_value(file_of(None, plan, &catalog())).unwrap();

        assert_eq!(
            file["focuses"][0]["production"],
            json!([
                {"id": "Weapons_I", "name": "Weapons I", "factories": 10, "designer": "Porsche"},
                {"id": "1936_Destroyer", "name": "1936 Destroyer", "factories": 3, "naval": true},
            ])
        );
        assert_eq!(
            file["focus_production"],
            json!({"Rhineland": [
                {"equipment": "Weapons_I", "factories": 10, "designer": "Porsche"},
                {"equipment": "Gone", "factories": 2},
                {"equipment": "1936_Destroyer", "factories": 3},
            ]})
        );
    }

    #[test]
    fn the_echo_names_each_focuss_technologies_and_leaves_out_lost_ones() {
        let mut plan = fields(&["Rhineland"]);
        plan.focus_technologies = BTreeMap::from([(
            "Rhineland".to_string(),
            vec!["Construction_I".to_string(), "Gone".to_string()],
        )]);
        let file = serde_json::to_value(file_of(None, plan, &catalog())).unwrap();

        assert_eq!(
            file["focuses"][0]["technologies"],
            json!([{"id": "Construction_I", "name": "Construction I"}])
        );
        assert_eq!(
            file["focus_technologies"],
            json!({"Rhineland": ["Construction_I", "Gone"]})
        );
    }

    #[test]
    fn the_echo_names_the_staff_and_their_posts_and_leaves_out_lost_ones() {
        let mut plan = fields(&["Rhineland"]);
        plan.focus_staff = BTreeMap::from([(
            "Rhineland".to_string(),
            vec!["Gone".to_string(), "Heinz_Guderian__Theorists".to_string()],
        )]);
        let file = serde_json::to_value(file_of(None, plan, &catalog())).unwrap();

        assert_eq!(
            file["focuses"][0]["staff"],
            json!([{"id": "Heinz_Guderian__Theorists", "name": "Heinz Guderian", "post": "Theorists"}])
        );
        assert_eq!(
            file["focus_staff"],
            json!({"Rhineland": ["Gone", "Heinz_Guderian__Theorists"]})
        );
    }

    #[test]
    fn the_echo_carries_each_focuss_comments() {
        let mut plan = fields(&["Rhineland", "Anschluss"]);
        plan.focus_comments = BTreeMap::from([(
            "Anschluss".to_string(),
            vec![
                "garder 2 PP".to_string(),
                "puis la Tchécoslovaquie".to_string(),
            ],
        )]);
        let file = serde_json::to_value(file_of(None, plan, &catalog())).unwrap();

        assert!(file["focuses"][0].get("comments").is_none());
        assert_eq!(
            file["focuses"][1]["comments"],
            json!(["garder 2 PP", "puis la Tchécoslovaquie"])
        );
        assert_eq!(
            file["focus_comments"],
            json!({"Anschluss": ["garder 2 PP", "puis la Tchécoslovaquie"]})
        );
    }

    #[test]
    fn the_echo_names_a_technologys_designer() {
        let mut plan = fields(&["Rhineland"]);
        plan.focus_technologies =
            BTreeMap::from([("Rhineland".to_string(), vec!["Construction_I".to_string()])]);
        plan.technology_designers =
            BTreeMap::from([("Construction_I".to_string(), "Porsche".to_string())]);
        let file = serde_json::to_value(file_of(None, plan, &catalog())).unwrap();

        assert_eq!(
            file["focuses"][0]["technologies"],
            json!([{"id": "Construction_I", "name": "Construction I", "designer": "Porsche"}])
        );
        assert_eq!(
            file["technology_designers"],
            json!({"Construction_I": "Porsche"})
        );
    }

    #[test]
    fn a_designer_an_older_plan_hired_is_not_echoed_as_staff() {
        let mut plan = fields(&["Rhineland"]);
        plan.focus_staff = BTreeMap::from([(
            "Rhineland".to_string(),
            vec![
                "Heinz_Guderian__Theorists".to_string(),
                "Porsche".to_string(),
            ],
        )]);
        let file = serde_json::to_value(file_of(None, plan, &catalog())).unwrap();

        assert_eq!(
            file["focuses"][0]["staff"],
            json!([{"id": "Heinz_Guderian__Theorists", "name": "Heinz Guderian", "post": "Theorists"}])
        );
    }

    #[test]
    fn a_file_from_before_designers_is_still_read() {
        let read = read_plan_file(&json!({
            "format": FILE_FORMAT, "version": 4, "focus_ids": ["Rhineland"],
            "focus_comments": {"Rhineland": ["note"]},
        }))
        .unwrap();
        assert_eq!(read["focus_comments"], json!({"Rhineland": ["note"]}));
        assert!(read.get("technology_designers").is_none());
    }

    #[test]
    fn a_file_from_before_comments_is_still_read() {
        let read = read_plan_file(&json!({
            "format": FILE_FORMAT, "version": 3, "focus_ids": ["Rhineland"],
            "focus_staff": {"Rhineland": ["Krupp"]},
        }))
        .unwrap();
        assert_eq!(read["focus_staff"], json!({"Rhineland": ["Krupp"]}));
        assert!(read.get("focus_comments").is_none());
    }

    #[test]
    fn a_file_from_before_staff_is_still_read() {
        let read = read_plan_file(&json!({
            "format": FILE_FORMAT, "version": 2, "focus_ids": ["Rhineland"],
            "focus_technologies": {"Rhineland": ["Construction_I"]},
        }))
        .unwrap();
        assert_eq!(
            read["focus_technologies"],
            json!({"Rhineland": ["Construction_I"]})
        );
        assert!(read.get("focus_staff").is_none());
    }

    #[test]
    fn a_file_from_before_technologies_is_still_read() {
        let read = read_plan_file(&json!({
            "format": FILE_FORMAT, "version": 1, "focus_ids": ["Rhineland"],
        }))
        .unwrap();
        assert_eq!(read["focus_ids"], json!(["Rhineland"]));
        assert!(read.get("focus_technologies").is_none());
    }

    #[test]
    fn the_readable_echo_is_ignored() {
        let mut file = exported_json();
        file["focuses"] = json!([{"id": "Something_else", "name": "made up"}]);
        let read = read_plan_file(&file).unwrap();
        assert_eq!(read["focus_ids"], json!(["Rhineland", "Anschluss"]));
        assert!(read.get("focuses").is_none());
    }

    #[test]
    fn json_that_is_not_an_object_is_refused() {
        for data in [Value::Null, json!([]), json!("a plan"), json!(3)] {
            assert_eq!(read_plan_file(&data), Err(PlanFileError::NotAnObject));
        }
    }

    #[test]
    fn json_that_is_not_one_of_ours_is_refused() {
        let error = read_plan_file(&json!({"focus_ids": ["Rhineland"]})).unwrap_err();
        assert_eq!(error, PlanFileError::WrongFormat);
        assert!(error.to_string().contains(FILE_FORMAT));
    }

    #[test]
    fn a_file_with_no_version_is_refused() {
        let mut file = exported_json();
        file.as_object_mut().unwrap().remove("version");
        assert_eq!(read_plan_file(&file), Err(PlanFileError::NoVersion));
    }

    #[test]
    fn a_version_that_is_not_a_version_is_refused() {
        for version in [json!(0), json!(-1), json!("1"), json!(1.0), json!(true)] {
            let mut file = exported_json();
            file["version"] = version;
            assert_eq!(read_plan_file(&file), Err(PlanFileError::NoVersion));
        }
    }

    #[test]
    fn a_file_from_a_newer_planner_is_refused_rather_than_misread() {
        let mut file = exported_json();
        file["version"] = json!(VERSION + 1);
        let error = read_plan_file(&file).unwrap_err();
        assert_eq!(error, PlanFileError::TooNew(VERSION + 1));
        assert!(error.to_string().contains(&(VERSION + 1).to_string()));
    }

    #[test]
    fn the_values_are_handed_over_as_they_came() {
        let read = read_plan_file(&json!({
            "format": FILE_FORMAT, "version": VERSION, "focus_ids": "nonsense",
        }))
        .unwrap();
        assert_eq!(read["focus_ids"], "nonsense");
    }
}
