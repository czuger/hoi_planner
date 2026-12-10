//! The readable echo of an exported plan: each focus spelled out for whoever opens the file.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::domain::{
    Catalogs, DoctrineCatalog, EquipmentCatalog, EventKind, GameEventCatalog, PlanFields,
    ProductionLine, ScheduleRow, StaffCatalog, TechnologyCatalog,
};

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

impl EchoRow {
    /// One dated focus of the plan, with what the plan attaches to it named from the catalogs.
    pub(crate) fn new(row: ScheduleRow, fields: &PlanFields, catalogs: &Catalogs) -> EchoRow {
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
    }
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
