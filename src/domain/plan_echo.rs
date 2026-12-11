//! The readable echo of an exported plan: each focus spelled out for whoever opens the file.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::domain::{
    Catalogs, DoctrineCatalog, EquipmentCatalog, EventKind, GameEventCatalog, PlanFields,
    ProductionChange, ScheduleRow, StaffCatalog, TechnologyCatalog,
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
    /// What it does to the production lines: those it starts, changes or stops.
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
    /// One dated focus of the plan, with what the plan attaches to it named from the catalogs;
    /// `production` is what the focus does to the lines, from `production_changes`.
    pub(crate) fn new(
        row: ScheduleRow,
        fields: &PlanFields,
        production: &[ProductionChange],
        catalogs: &Catalogs,
    ) -> EchoRow {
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
            production: echo_production(production, &catalogs.equipment, &catalogs.staff),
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

/// What a focus does to a production line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EchoChange {
    /// The focus starts the line.
    New,
    /// The focus changes its item, its factories or its designer.
    Changed,
    /// The focus stops it.
    Stopped,
}

/// One production line as the file spells it out next to a focus that starts, changes or
/// stops it; what it was before is only said where it differs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoProduction {
    /// The line's id in the plan.
    pub line: String,
    /// What the focus does to it.
    pub change: EchoChange,
    /// The item's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// How many factories, or dockyards for a hull, are set on it; none once stopped.
    pub factories: i64,
    /// Whether they are dockyards.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub naval: bool,
    /// The name of the designer running it, when one is chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub designer: Option<String>,
    /// The name of the item it produced before, when the focus switches it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_before: Option<String>,
    /// How many factories it had before, when the focus changes them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub factories_before: Option<i64>,
    /// Whether the focus changes its designer; `designer` then says to whom, or that it has none.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub designer_changed: bool,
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

/// What a focus does to the production lines, by name, leaving out the lines whose item the
/// catalog has lost.
fn echo_production(
    changes: &[ProductionChange],
    equipment: &EquipmentCatalog,
    staff: &StaffCatalog,
) -> Vec<EchoProduction> {
    let designer_name = |id: Option<&str>| Some(staff.get(id?)?.name.clone());
    changes
        .iter()
        .filter_map(|change| Some((change, equipment.get(&change.now.equipment)?)))
        .map(|(change, item)| {
            let now = &change.now;
            let before = change.before.as_ref();
            let kind = match before {
                None => EchoChange::New,
                Some(_) if change.stops() => EchoChange::Stopped,
                Some(_) => EchoChange::Changed,
            };
            let changed = kind == EchoChange::Changed;
            EchoProduction {
                line: now.line.clone(),
                change: kind,
                id: item.id.clone(),
                name: item.name.clone(),
                factories: now.factories,
                naval: item.naval,
                designer: designer_name(now.designer.as_deref()),
                name_before: before
                    .filter(|before| changed && before.equipment != now.equipment)
                    .map(|before| item_name(&before.equipment, equipment)),
                factories_before: before
                    .filter(|before| changed && before.factories != now.factories)
                    .map(|before| before.factories),
                designer_changed: before
                    .is_some_and(|before| changed && before.designer != now.designer),
            }
        })
        .collect()
}

/// An item's name, or its id spelled out when the catalog has lost it.
fn item_name(id: &str, equipment: &EquipmentCatalog) -> String {
    equipment
        .get(id)
        .map(|item| item.name.clone())
        .unwrap_or_else(|| id.replace('_', " "))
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
