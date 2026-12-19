use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;
use thiserror::Error;

use crate::domain::construction_fields::focus_construction;
use crate::domain::design_fields::focus_designs;
use crate::domain::rules::{
    DEFAULT_DAYS_PER_FOCUS, MAX_LINE_FACTORIES, MAX_PROJECT_FACTORIES, MAX_PROJECT_LEVELS,
    MAX_UPGRADE_LEVEL,
};
use crate::domain::{ConstructionProject, Design, ProductionLine, assign_line_ids};

/// Why a posted body is not a plan.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PlanFieldsError {
    /// `focus_ids` is not a list.
    #[error("focus_ids doit être une liste.")]
    FocusIdsNotAList,
    /// `focus_ids` holds something other than text.
    #[error("focus_ids doit contenir des identifiants de focus.")]
    FocusIdsNotIds,
    /// `start_date` is not text.
    #[error("start_date doit être un texte.")]
    StartDateNotText,
    /// `days_per_focus` is not a whole number.
    #[error("days_per_focus doit être un nombre entier.")]
    DaysNotANumber,
    /// `days_per_focus` is below one.
    #[error("days_per_focus doit valoir au moins 1.")]
    DaysTooLow,
    /// `focus_days` is not an object.
    #[error("focus_days doit être un objet.")]
    MarksNotAnObject,
    /// A value of `focus_days` is not a whole number.
    #[error("focus_days doit contenir des nombres entiers.")]
    MarksNotNumbers,
    /// A value of `focus_days` is below one.
    #[error("focus_days doit valoir au moins 1.")]
    MarksTooLow,
    /// `focus_technologies` is not an object.
    #[error("focus_technologies doit être un objet.")]
    TechnologiesNotAnObject,
    /// A value of `focus_technologies` is not a list of ids.
    #[error("focus_technologies doit contenir des listes d'identifiants de technologie.")]
    TechnologiesNotLists,
    /// `focus_staff` is not an object.
    #[error("focus_staff doit être un objet.")]
    StaffNotAnObject,
    /// A value of `focus_staff` is not a list of ids.
    #[error("focus_staff doit contenir des listes d'identifiants de l'état-major.")]
    StaffNotLists,
    /// `focus_comments` is not an object.
    #[error("focus_comments doit être un objet.")]
    CommentsNotAnObject,
    /// A value of `focus_comments` is not a list of texts.
    #[error("focus_comments doit contenir des listes de textes.")]
    CommentsNotLists,
    /// `technology_designers` is not an object.
    #[error("technology_designers doit être un objet.")]
    DesignersNotAnObject,
    /// A value of `technology_designers` is not an id.
    #[error(
        "technology_designers doit associer des technologies à des identifiants de concepteur."
    )]
    DesignersNotIds,
    /// `focus_production` is not an object.
    #[error("focus_production doit être un objet.")]
    ProductionNotAnObject,
    /// A value of `focus_production` is not a list of production lines.
    #[error(
        "focus_production doit contenir des listes de lignes de production (line, equipment, factories, designer)."
    )]
    ProductionNotLines,
    /// A production line takes fewer factories than none, or more than any country has.
    #[error(
        "Une ligne de production prend de 0 à {MAX_LINE_FACTORIES} usines (0 arrête la ligne)."
    )]
    FactoriesOutOfRange,
    /// `focus_construction` is not an object.
    #[error("focus_construction doit être un objet.")]
    ConstructionNotAnObject,
    /// A value of `focus_construction` is not a list of construction projects.
    #[error(
        "focus_construction doit contenir des listes de constructions (project, building, state, levels, factories)."
    )]
    ConstructionNotProjects,
    /// A project takes fewer civilian factories than none, or more than the game allows.
    #[error("Une construction prend de 0 à {MAX_PROJECT_FACTORIES} usines civiles (0 l'arrête).")]
    ProjectFactoriesOutOfRange,
    /// A project queues no level, or more than a building can have.
    #[error("Une construction a un nombre max de 1 à {MAX_PROJECT_LEVELS}.")]
    ProjectLevelsOutOfRange,
    /// `focus_designs` is not an object.
    #[error("focus_designs doit être un objet.")]
    DesignsNotAnObject,
    /// A value of `focus_designs` is not a list of designs.
    #[error(
        "focus_designs doit contenir des listes de conceptions (design, name, chassis, modules, engine_level, armor_level)."
    )]
    DesignsNotDesigns,
    /// A design is made in a designer this app does not have.
    #[error("Une conception est un char, un avion ou un navire, pas « {0} ».")]
    UnknownDesignKind(String),
    /// A design fills a slot its designer does not have.
    #[error("Une conception n'a pas d'emplacement « {0} ».")]
    UnknownDesignSlot(String),
    /// A design's engine or armor is upgraded out of the game's range.
    #[error(
        "Le moteur et le blindage d'une conception s'améliorent de 0 à {MAX_UPGRADE_LEVEL} niveaux."
    )]
    UpgradeOutOfRange,
    /// `focus_doctrines` is not an object.
    #[error("focus_doctrines doit être un objet.")]
    DoctrinesNotAnObject,
    /// A value of `focus_doctrines` is not a list of ids.
    #[error("focus_doctrines doit contenir des listes d'identifiants de doctrine.")]
    DoctrinesNotLists,
    /// `focus_events` is not an object.
    #[error("focus_events doit être un objet.")]
    EventsNotAnObject,
    /// A value of `focus_events` is not a list of ids.
    #[error("focus_events doit contenir des listes d'identifiants d'événement ou de décision.")]
    EventsNotLists,
    /// `event_options` is not an object.
    #[error("event_options doit être un objet.")]
    OptionsNotAnObject,
    /// A value of `event_options` is not the place of an option.
    #[error("event_options doit associer des événements au rang d'une option, à partir de 0.")]
    OptionsNotIndexes,
}

/// What a plan is made of, whichever way it arrives: a save, the draft, an export, a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanFields {
    /// Focus ids, in order.
    pub focus_ids: Vec<String>,
    /// The date as posted: free text in the browser, read leniently by `parse_start`.
    pub start_date: Option<String>,
    /// What an unmarked focus costs.
    pub days_per_focus: i64,
    /// `{focus id: days}` for the focuses that differ.
    pub focus_days: BTreeMap<String, i64>,
    /// `{focus id: [technology ids]}`, in the order they sit next to the focus.
    pub focus_technologies: BTreeMap<String, Vec<String>>,
    /// `{focus id: [staff ids]}`, in the order they sit next to the focus.
    pub focus_staff: BTreeMap<String, Vec<String>>,
    /// `{focus id: [text]}`, free comments in the order they sit next to the focus.
    pub focus_comments: BTreeMap<String, Vec<String>>,
    /// `{technology id: staff id}`: the designer each tagged technology is meant for.
    pub technology_designers: BTreeMap<String, String>,
    /// `{focus id: [production lines]}`, in the order they sit next to the focus.
    pub focus_production: BTreeMap<String, Vec<ProductionLine>>,
    /// `{focus id: [construction projects]}`, in the order they sit next to the focus.
    pub focus_construction: BTreeMap<String, Vec<ConstructionProject>>,
    /// `{focus id: [tank designs]}`: the designs made on each focus, in their order.
    pub focus_designs: BTreeMap<String, Vec<Design>>,
    /// `{focus id: [doctrine ids]}`, in the order they sit next to the focus.
    pub focus_doctrines: BTreeMap<String, Vec<String>>,
    /// `{focus id: [event or decision ids]}`, in the order they sit next to the focus.
    pub focus_events: BTreeMap<String, Vec<String>>,
    /// `{event id: option}`: the place, from 0, of the option a planned event is meant to take.
    pub event_options: BTreeMap<String, i64>,
}

impl PlanFields {
    /// Reads the plan out of a posted JSON object.
    ///
    /// Only shape and sign are checked, not the three terms the page offers: what is worth
    /// refusing is a term no schedule could be drawn from.
    ///
    /// # Errors
    /// Returns what is wrong with the first field that cannot be part of a plan.
    pub fn from_json(payload: &Value) -> Result<PlanFields, PlanFieldsError> {
        Ok(PlanFields {
            focus_ids: focus_ids(payload.get("focus_ids"))?,
            start_date: start_date(payload.get("start_date"))?,
            days_per_focus: days_per_focus(payload.get("days_per_focus"))?,
            focus_days: focus_days(payload.get("focus_days"))?,
            focus_technologies: attached_lists(
                payload.get("focus_technologies"),
                PlanFieldsError::TechnologiesNotAnObject,
                PlanFieldsError::TechnologiesNotLists,
            )?,
            focus_staff: attached_lists(
                payload.get("focus_staff"),
                PlanFieldsError::StaffNotAnObject,
                PlanFieldsError::StaffNotLists,
            )?,
            focus_comments: attached_lists(
                payload.get("focus_comments"),
                PlanFieldsError::CommentsNotAnObject,
                PlanFieldsError::CommentsNotLists,
            )?,
            technology_designers: technology_designers(payload.get("technology_designers"))?,
            focus_production: focus_production(payload.get("focus_production"))?,
            focus_construction: focus_construction(payload.get("focus_construction"))?,
            focus_designs: focus_designs(payload.get("focus_designs"))?,
            focus_doctrines: attached_lists(
                payload.get("focus_doctrines"),
                PlanFieldsError::DoctrinesNotAnObject,
                PlanFieldsError::DoctrinesNotLists,
            )?,
            focus_events: attached_lists(
                payload.get("focus_events"),
                PlanFieldsError::EventsNotAnObject,
                PlanFieldsError::EventsNotLists,
            )?,
            event_options: event_options(payload.get("event_options"))?,
        })
    }

    /// A body with nothing in it, which is what no JSON at all reads as.
    pub fn empty() -> PlanFields {
        PlanFields {
            focus_ids: Vec::new(),
            start_date: None,
            days_per_focus: DEFAULT_DAYS_PER_FOCUS,
            focus_days: BTreeMap::new(),
            focus_technologies: BTreeMap::new(),
            focus_staff: BTreeMap::new(),
            focus_comments: BTreeMap::new(),
            technology_designers: BTreeMap::new(),
            focus_production: BTreeMap::new(),
            focus_construction: BTreeMap::new(),
            focus_designs: BTreeMap::new(),
            focus_doctrines: BTreeMap::new(),
            focus_events: BTreeMap::new(),
            event_options: BTreeMap::new(),
        }
    }
}

/// The name in a posted body, as text; a number is what it reads as, `null` is no name.
pub fn posted_name(payload: &Value) -> Option<String> {
    match payload.get("name")? {
        Value::String(name) => Some(name.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// An empty value of any JSON type counts as the field not being posted.
pub(crate) fn is_blank(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::Bool(flag)) => !flag,
        Some(Value::Number(number)) => number.as_f64() == Some(0.0),
        Some(Value::String(text)) => text.is_empty(),
        Some(Value::Array(items)) => items.is_empty(),
        Some(Value::Object(fields)) => fields.is_empty(),
    }
}

fn focus_ids(value: Option<&Value>) -> Result<Vec<String>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(Vec::new());
    }
    let Some(Value::Array(items)) = value else {
        return Err(PlanFieldsError::FocusIdsNotAList);
    };
    ids(items, PlanFieldsError::FocusIdsNotIds)
}

fn ids(items: &[Value], not_ids: PlanFieldsError) -> Result<Vec<String>, PlanFieldsError> {
    items
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or_else(|| not_ids.clone())
        })
        .collect()
}

fn start_date(value: Option<&Value>) -> Result<Option<String>, PlanFieldsError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(PlanFieldsError::StartDateNotText),
    }
}

fn days_per_focus(value: Option<&Value>) -> Result<i64, PlanFieldsError> {
    // `is_blank` would turn a posted 0 into the default and slip past the check below.
    let days = match value {
        None | Some(Value::Null) => DEFAULT_DAYS_PER_FOCUS,
        Some(Value::String(text)) if text.is_empty() => DEFAULT_DAYS_PER_FOCUS,
        Some(given) => whole_number(given).ok_or(PlanFieldsError::DaysNotANumber)?,
    };
    if days < 1 {
        return Err(PlanFieldsError::DaysTooLow);
    }
    Ok(days)
}

fn focus_days(value: Option<&Value>) -> Result<BTreeMap<String, i64>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(BTreeMap::new());
    }
    let Some(Value::Object(marks)) = value else {
        return Err(PlanFieldsError::MarksNotAnObject);
    };
    let mut focus_days = BTreeMap::new();
    for (focus_id, term) in marks {
        let days = whole_number(term).ok_or(PlanFieldsError::MarksNotNumbers)?;
        if days < 1 {
            return Err(PlanFieldsError::MarksTooLow);
        }
        focus_days.insert(focus_id.clone(), days);
    }
    Ok(focus_days)
}

/// `{focus id: [text]}`, what a focus carries: its technologies, its staff, or its comments.
fn attached_lists(
    value: Option<&Value>,
    not_an_object: PlanFieldsError,
    not_lists: PlanFieldsError,
) -> Result<BTreeMap<String, Vec<String>>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(BTreeMap::new());
    }
    let Some(Value::Object(attached)) = value else {
        return Err(not_an_object);
    };
    attached
        .iter()
        .map(|(focus_id, list)| {
            let Value::Array(items) = list else {
                return Err(not_lists.clone());
            };
            Ok((focus_id.clone(), ids(items, not_lists.clone())?))
        })
        .collect()
}

fn technology_designers(
    value: Option<&Value>,
) -> Result<BTreeMap<String, String>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(BTreeMap::new());
    }
    let Some(Value::Object(tags)) = value else {
        return Err(PlanFieldsError::DesignersNotAnObject);
    };
    tags.iter()
        .map(|(technology_id, designer)| {
            let designer = designer.as_str().ok_or(PlanFieldsError::DesignersNotIds)?;
            Ok((technology_id.clone(), designer.to_string()))
        })
        .collect()
}

fn focus_production(
    value: Option<&Value>,
) -> Result<BTreeMap<String, Vec<ProductionLine>>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(BTreeMap::new());
    }
    let Some(Value::Object(attached)) = value else {
        return Err(PlanFieldsError::ProductionNotAnObject);
    };
    attached
        .iter()
        .map(|(focus_id, lines)| {
            let Value::Array(lines) = lines else {
                return Err(PlanFieldsError::ProductionNotLines);
            };
            let lines = lines
                .iter()
                .map(production_line)
                .collect::<Result<_, _>>()?;
            Ok((focus_id.clone(), lines))
        })
        .collect::<Result<_, _>>()
        .map(|mut production| {
            assign_line_ids(&mut production);
            production
        })
}

/// `{event id: option}`, each option the place of one in the event's list, from 0.
fn event_options(value: Option<&Value>) -> Result<BTreeMap<String, i64>, PlanFieldsError> {
    if is_blank(value) {
        return Ok(BTreeMap::new());
    }
    let Some(Value::Object(options)) = value else {
        return Err(PlanFieldsError::OptionsNotAnObject);
    };
    options
        .iter()
        .map(|(event_id, option)| {
            let option = whole_number(option)
                .filter(|option| *option >= 0)
                .ok_or(PlanFieldsError::OptionsNotIndexes)?;
            Ok((event_id.clone(), option))
        })
        .collect()
}

/// `{line, equipment, factories, designer}`: the line left out in a plan from before lines
/// could change, the designer left out, `null` or empty when none is chosen.
fn production_line(value: &Value) -> Result<ProductionLine, PlanFieldsError> {
    let line = match value.get("line") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(id)) => id.clone(),
        Some(_) => return Err(PlanFieldsError::ProductionNotLines),
    };
    let equipment = value
        .get("equipment")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or(PlanFieldsError::ProductionNotLines)?;
    let factories = value
        .get("factories")
        .and_then(whole_number)
        .ok_or(PlanFieldsError::ProductionNotLines)?;
    if !(0..=MAX_LINE_FACTORIES).contains(&factories) {
        return Err(PlanFieldsError::FactoriesOutOfRange);
    }
    let designer = match value.get("designer") {
        None | Some(Value::Null) => None,
        Some(Value::String(id)) => Some(id.clone()).filter(|id| !id.is_empty()),
        Some(_) => return Err(PlanFieldsError::ProductionNotLines),
    };
    Ok(ProductionLine {
        line,
        equipment: equipment.to_string(),
        factories,
        designer,
    })
}

/// A number however the browser or a file wrote it: `35`, `35.0`, `"35"`.
pub(crate) fn whole_number(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number.as_i64().or_else(|| truncated(number.as_f64()?)),
        Value::String(text) => text.trim().parse().ok(),
        Value::Bool(flag) => Some(i64::from(*flag)),
        _ => None,
    }
}

fn truncated(number: f64) -> Option<i64> {
    // i64::MAX rounds up to 2^63 as a float, which no longer fits.
    let in_range = number >= i64::MIN as f64 && number < i64::MAX as f64;
    in_range.then_some(number as i64)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn read(payload: Value) -> Result<PlanFields, PlanFieldsError> {
        PlanFields::from_json(&payload)
    }

    #[test]
    fn an_empty_body_is_an_empty_plan() {
        assert_eq!(read(json!({})), Ok(PlanFields::empty()));
    }

    #[test]
    fn the_whole_plan_is_read() {
        let fields = read(json!({
            "focus_ids": ["A", "B"],
            "start_date": "1937-05-02",
            "days_per_focus": 20,
            "focus_days": {"A": 70},
        }))
        .unwrap();
        assert_eq!(fields.focus_ids, ["A", "B"]);
        assert_eq!(fields.start_date.as_deref(), Some("1937-05-02"));
        assert_eq!(fields.days_per_focus, 20);
        assert_eq!(fields.focus_days["A"], 70);
    }

    #[test]
    fn focus_ids_must_be_a_list_of_ids() {
        assert_eq!(
            read(json!({"focus_ids": "A"})),
            Err(PlanFieldsError::FocusIdsNotAList)
        );
        assert_eq!(
            read(json!({"focus_ids": ["A", 7]})),
            Err(PlanFieldsError::FocusIdsNotIds)
        );
    }

    #[test]
    fn a_start_date_must_be_text() {
        assert_eq!(
            read(json!({"start_date": 1936})),
            Err(PlanFieldsError::StartDateNotText)
        );
    }

    #[test]
    fn days_per_focus_must_be_a_positive_whole_number() {
        assert_eq!(
            read(json!({"days_per_focus": "soon"})),
            Err(PlanFieldsError::DaysNotANumber)
        );
        assert_eq!(
            read(json!({"days_per_focus": 0})),
            Err(PlanFieldsError::DaysTooLow)
        );
        assert_eq!(
            read(json!({"days_per_focus": [35]})),
            Err(PlanFieldsError::DaysNotANumber)
        );
    }

    #[test]
    fn days_per_focus_is_read_however_it_was_written() {
        for given in [json!(40), json!(40.7), json!("40"), json!(" 40 ")] {
            let fields = read(json!({ "days_per_focus": given })).unwrap();
            assert_eq!(fields.days_per_focus, 40);
        }
    }

    #[test]
    fn an_empty_days_per_focus_is_the_default() {
        for given in [json!(""), Value::Null] {
            let fields = read(json!({ "days_per_focus": given })).unwrap();
            assert_eq!(fields.days_per_focus, DEFAULT_DAYS_PER_FOCUS);
        }
    }

    #[test]
    fn a_number_too_large_to_store_is_not_a_number() {
        assert_eq!(
            read(json!({"days_per_focus": 1e30})),
            Err(PlanFieldsError::DaysNotANumber)
        );
    }

    #[test]
    fn focus_days_must_be_an_object_of_positive_whole_numbers() {
        assert_eq!(
            read(json!({"focus_days": [70, 35]})),
            Err(PlanFieldsError::MarksNotAnObject)
        );
        assert_eq!(
            read(json!({"focus_days": {"A": "soon"}})),
            Err(PlanFieldsError::MarksNotNumbers)
        );
        assert_eq!(
            read(json!({"focus_days": {"A": null}})),
            Err(PlanFieldsError::MarksNotNumbers)
        );
        assert_eq!(
            read(json!({"focus_days": {"A": 0}})),
            Err(PlanFieldsError::MarksTooLow)
        );
    }

    #[test]
    fn technologies_are_read_by_focus_in_their_order() {
        let fields = read(json!({"focus_technologies": {"A": ["T2", "T1"]}})).unwrap();
        assert_eq!(fields.focus_technologies["A"], ["T2", "T1"]);
    }

    #[test]
    fn focus_technologies_must_be_an_object_of_lists_of_ids() {
        assert_eq!(
            read(json!({"focus_technologies": ["T1"]})),
            Err(PlanFieldsError::TechnologiesNotAnObject)
        );
        assert_eq!(
            read(json!({"focus_technologies": {"A": "T1"}})),
            Err(PlanFieldsError::TechnologiesNotLists)
        );
        assert_eq!(
            read(json!({"focus_technologies": {"A": [7]}})),
            Err(PlanFieldsError::TechnologiesNotLists)
        );
    }

    #[test]
    fn staff_are_read_by_focus_in_their_order() {
        let fields =
            read(json!({"focus_staff": {"A": ["Krupp", "Heinz_Guderian__Theorists"]}})).unwrap();
        assert_eq!(
            fields.focus_staff["A"],
            ["Krupp", "Heinz_Guderian__Theorists"]
        );
    }

    #[test]
    fn focus_staff_must_be_an_object_of_lists_of_ids() {
        assert_eq!(
            read(json!({"focus_staff": ["Krupp"]})),
            Err(PlanFieldsError::StaffNotAnObject)
        );
        assert_eq!(
            read(json!({"focus_staff": {"A": "Krupp"}})),
            Err(PlanFieldsError::StaffNotLists)
        );
        assert_eq!(
            read(json!({"focus_staff": {"A": ["Krupp", 7]}})),
            Err(PlanFieldsError::StaffNotLists)
        );
    }

    #[test]
    fn comments_are_read_by_focus_in_their_order() {
        let fields =
            read(json!({"focus_comments": {"A": ["garder 2 PP", "puis l'Autriche"]}})).unwrap();
        assert_eq!(
            fields.focus_comments["A"],
            ["garder 2 PP", "puis l'Autriche"]
        );
    }

    #[test]
    fn focus_comments_must_be_an_object_of_lists_of_texts() {
        assert_eq!(
            read(json!({"focus_comments": ["note"]})),
            Err(PlanFieldsError::CommentsNotAnObject)
        );
        assert_eq!(
            read(json!({"focus_comments": {"A": "note"}})),
            Err(PlanFieldsError::CommentsNotLists)
        );
        assert_eq!(
            read(json!({"focus_comments": {"A": ["note", 7]}})),
            Err(PlanFieldsError::CommentsNotLists)
        );
    }

    #[test]
    fn technology_designers_are_read() {
        let fields = read(json!({"technology_designers": {"Heavy_Tank_I": "Porsche"}})).unwrap();
        assert_eq!(fields.technology_designers["Heavy_Tank_I"], "Porsche");
    }

    #[test]
    fn technology_designers_must_be_an_object_of_ids() {
        assert_eq!(
            read(json!({"technology_designers": ["Porsche"]})),
            Err(PlanFieldsError::DesignersNotAnObject)
        );
        assert_eq!(
            read(json!({"technology_designers": {"Heavy_Tank_I": ["Porsche"]}})),
            Err(PlanFieldsError::DesignersNotIds)
        );
    }

    #[test]
    fn production_lines_are_read_by_focus_in_their_order() {
        let fields = read(json!({"focus_production": {"A": [
            {"equipment": "Weapons_I", "factories": 10, "designer": "Rheinmetall"},
            {"equipment": "Truck", "factories": "3", "designer": null},
        ]}}))
        .unwrap();
        let lines = &fields.focus_production["A"];
        assert_eq!(lines[0].equipment, "Weapons_I");
        assert_eq!(lines[0].factories, 10);
        assert_eq!(lines[0].designer.as_deref(), Some("Rheinmetall"));
        assert_eq!(lines[1].factories, 3);
        assert_eq!(lines[1].designer, None);
    }

    #[test]
    fn a_line_keeps_its_id_and_one_from_before_ids_gets_one() {
        let fields = read(json!({"focus_production": {
            "A": [{"line": "l1", "equipment": "Weapons_I", "factories": 10}],
            "B": [{"equipment": "Truck", "factories": 3}, {"line": "l1", "equipment": "Weapons_I", "factories": 0}],
        }}))
        .unwrap();
        assert_eq!(fields.focus_production["A"][0].line, "l1");
        assert_eq!(fields.focus_production["B"][0].line, "l2");
        assert_eq!(fields.focus_production["B"][1].line, "l1");
    }

    #[test]
    fn a_line_id_must_be_text() {
        assert_eq!(
            read(
                json!({"focus_production": {"A": [{"line": 3, "equipment": "Truck", "factories": 2}]}})
            ),
            Err(PlanFieldsError::ProductionNotLines)
        );
    }

    #[test]
    fn focus_production_must_be_an_object_of_lists_of_lines() {
        assert_eq!(
            read(json!({"focus_production": ["Truck"]})),
            Err(PlanFieldsError::ProductionNotAnObject)
        );
        assert_eq!(
            read(json!({"focus_production": {"A": ["Truck"]}})),
            Err(PlanFieldsError::ProductionNotLines)
        );
        assert_eq!(
            read(json!({"focus_production": {"A": [{"factories": 2}]}})),
            Err(PlanFieldsError::ProductionNotLines)
        );
        assert_eq!(
            read(
                json!({"focus_production": {"A": [{"equipment": "Truck", "factories": 2, "designer": 7}]}})
            ),
            Err(PlanFieldsError::ProductionNotLines)
        );
    }

    #[test]
    fn a_production_line_takes_no_factory_to_stop_but_not_fewer_nor_too_many() {
        let stopped = read(
            json!({"focus_production": {"A": [{"line": "l1", "equipment": "Truck", "factories": 0}]}}),
        )
        .unwrap();
        assert_eq!(stopped.focus_production["A"][0].factories, 0);
        for factories in [-3, MAX_LINE_FACTORIES + 1] {
            assert_eq!(
                read(
                    json!({"focus_production": {"A": [{"equipment": "Truck", "factories": factories}]}})
                ),
                Err(PlanFieldsError::FactoriesOutOfRange)
            );
        }
    }

    #[test]
    fn doctrines_and_events_are_read_by_focus_in_their_order() {
        let fields = read(json!({
            "focus_doctrines": {"A": ["Trade_Interdiction", "Wolfpacks"]},
            "focus_events": {"A": ["germany.4", "GER_reichskommissariat_norwegen"]},
            "event_options": {"germany.4": 1, "germany.5": "0"},
        }))
        .unwrap();
        assert_eq!(
            fields.focus_doctrines["A"],
            ["Trade_Interdiction", "Wolfpacks"]
        );
        assert_eq!(
            fields.focus_events["A"],
            ["germany.4", "GER_reichskommissariat_norwegen"]
        );
        assert_eq!(fields.event_options["germany.4"], 1);
        assert_eq!(fields.event_options["germany.5"], 0);
    }

    #[test]
    fn focus_doctrines_and_focus_events_must_be_objects_of_lists_of_ids() {
        assert_eq!(
            read(json!({"focus_doctrines": ["Wolfpacks"]})),
            Err(PlanFieldsError::DoctrinesNotAnObject)
        );
        assert_eq!(
            read(json!({"focus_doctrines": {"A": [7]}})),
            Err(PlanFieldsError::DoctrinesNotLists)
        );
        assert_eq!(
            read(json!({"focus_events": "germany.4"})),
            Err(PlanFieldsError::EventsNotAnObject)
        );
        assert_eq!(
            read(json!({"focus_events": {"A": "germany.4"}})),
            Err(PlanFieldsError::EventsNotLists)
        );
    }

    #[test]
    fn an_event_option_is_a_place_from_zero() {
        assert_eq!(
            read(json!({"event_options": [1]})),
            Err(PlanFieldsError::OptionsNotAnObject)
        );
        for option in [json!(-1), json!("first"), json!([0])] {
            assert_eq!(
                read(json!({"event_options": {"germany.4": option}})),
                Err(PlanFieldsError::OptionsNotIndexes)
            );
        }
    }

    #[test]
    fn a_posted_name_is_read_as_text() {
        assert_eq!(
            posted_name(&json!({"name": "Rush"})).as_deref(),
            Some("Rush")
        );
        assert_eq!(posted_name(&json!({"name": 7})).as_deref(), Some("7"));
        assert_eq!(posted_name(&json!({"name": null})), None);
        assert_eq!(posted_name(&json!({})), None);
    }
}
