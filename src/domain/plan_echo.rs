//! The readable echo of an exported plan: each focus spelled out for whoever opens the file.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::domain::{
    BuildingCatalog, Catalogs, ConstructionChange, Design, DesignKind, DoctrineCatalog,
    EquipmentCatalog, EventKind, GameEventCatalog, GermanStateCatalog, PlanFields,
    ProductionChange, ScheduleRow, StaffCatalog, TechnologyCatalog, design_of,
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
    /// The tank designs made on it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub designs: Vec<EchoDesign>,
    /// What it does to the production lines: those it starts, changes or stops.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub production: Vec<EchoProduction>,
    /// What it does to the construction projects: those it starts, changes or stops.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub construction: Vec<EchoConstruction>,
    /// The doctrines picked from its date.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub doctrines: Vec<EchoDoctrine>,
    /// The events and decisions meant to come from its date.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<EchoEvent>,
}

impl EchoRow {
    /// One dated focus of the plan, with what the plan attaches to it named from the catalogs;
    /// `production` and `construction` are what the focus does to the lines and the projects,
    /// from `snapshot_changes`.
    pub(crate) fn new(
        row: ScheduleRow,
        fields: &PlanFields,
        production: &[ProductionChange],
        construction: &[ConstructionChange],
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
            designs: echo_designs(fields.focus_designs.get(id), catalogs),
            production: echo_production(
                production,
                &ItemNames::new(fields, catalogs),
                &catalogs.staff,
            ),
            construction: echo_construction(construction, &catalogs.buildings, &catalogs.states),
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

/// One tank design as the file spells it out next to the focus it is made on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoDesign {
    /// The design's id in the plan, which a production line names as `design:<id>`.
    pub design: String,
    /// The designer it is made in, a tank when unsaid.
    #[serde(skip_serializing_if = "DesignKind::is_tank")]
    pub kind: DesignKind,
    /// The name given to it, or its chassis's when it has none.
    pub name: String,
    /// The chassis's id, or the airframe's.
    pub chassis_id: String,
    /// The chassis's name, or the airframe's.
    pub chassis: String,
    /// The modules' names, in the order of the designer's slots.
    pub modules: Vec<String>,
    /// The engine's upgrade level.
    #[serde(skip_serializing_if = "is_zero")]
    pub engine_level: i64,
    /// The armor's upgrade level.
    #[serde(skip_serializing_if = "is_zero")]
    pub armor_level: i64,
    /// Its production cost, to two decimals.
    pub cost: String,
}

fn is_zero(level: &i64) -> bool {
    *level == 0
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

/// What a focus does to a production line or a construction project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EchoChange {
    /// The focus starts it.
    New,
    /// The focus changes it: a line's item, factories or designer, a project's state, levels
    /// or factories.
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

/// One construction project as the file spells it out next to a focus that starts, changes
/// or stops it; what it was before is only said where it differs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EchoConstruction {
    /// The project's id in the plan.
    pub project: String,
    /// What the focus does to it.
    pub change: EchoChange,
    /// The building's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The name of the state it is built in.
    pub state: String,
    /// How many levels are queued.
    pub levels: i64,
    /// How many civilian factories are assigned to it; none once stopped.
    pub factories: i64,
    /// The state it was built in before, when the focus moves it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_before: Option<String>,
    /// How many levels were queued before, when the focus changes them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub levels_before: Option<i64>,
    /// How many civilian factories it had before, when the focus changes them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub factories_before: Option<i64>,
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

/// A focus's designs by name, with what they cost; a chassis, airframe or module the designer
/// has lost is named from its id.
fn echo_designs(attached: Option<&Vec<Design>>, catalogs: &Catalogs) -> Vec<EchoDesign> {
    attached
        .into_iter()
        .flatten()
        .map(|design| {
            let chassis = frame_name(design, catalogs);
            EchoDesign {
                design: design.design.clone(),
                kind: design.kind,
                name: design_name(design, &chassis),
                modules: design
                    .kind
                    .slots()
                    .iter()
                    .filter_map(|slot| design.modules.get(*slot))
                    .map(|id| {
                        catalogs
                            .module_name(design, id)
                            .map_or_else(|| id.replace('_', " "), str::to_string)
                    })
                    .collect(),
                chassis,
                chassis_id: design.chassis.clone(),
                engine_level: design.engine_level,
                armor_level: design.armor_level,
                cost: format!("{:.2}", catalogs.design_cost(design)),
            }
        })
        .collect()
}

fn frame_name(design: &Design, catalogs: &Catalogs) -> String {
    catalogs
        .frame_name(design)
        .map_or_else(|| design.chassis.replace('_', " "), str::to_string)
}

fn design_name(design: &Design, chassis: &str) -> String {
    let name = design.name.trim();
    if name.is_empty() {
        chassis.to_string()
    } else {
        name.to_string()
    }
}

/// What a production line can build, named: an item of the catalog, or a design of the plan.
struct ItemNames<'a> {
    equipment: &'a EquipmentCatalog,
    designs: BTreeMap<&'a str, String>,
}

impl<'a> ItemNames<'a> {
    fn new(fields: &'a PlanFields, catalogs: &'a Catalogs) -> ItemNames<'a> {
        let designs = fields
            .focus_designs
            .values()
            .flatten()
            .map(|design| {
                let chassis = frame_name(design, catalogs);
                (design.design.as_str(), design_name(design, &chassis))
            })
            .collect();
        ItemNames {
            equipment: &catalogs.equipment,
            designs,
        }
    }

    /// The item's id, name and whether dockyards build it; none when nothing answers to it.
    fn get(&self, id: &str) -> Option<(String, String, bool)> {
        match design_of(id) {
            Some(design) => Some((id.to_string(), self.designs.get(design)?.clone(), false)),
            None => {
                let item = self.equipment.get(id)?;
                Some((item.id.clone(), item.name.clone(), item.naval))
            }
        }
    }

    fn name(&self, id: &str) -> String {
        self.get(id)
            .map_or_else(|| id.replace('_', " "), |(_, name, _)| name)
    }
}

/// What a focus does to the production lines, by name, leaving out the lines whose item the
/// catalog, or the plan's designs, have lost.
fn echo_production(
    changes: &[ProductionChange],
    items: &ItemNames,
    staff: &StaffCatalog,
) -> Vec<EchoProduction> {
    let designer_name = |id: Option<&str>| Some(staff.get(id?)?.name.clone());
    changes
        .iter()
        .filter_map(|change| Some((change, items.get(&change.now.equipment)?)))
        .map(|(change, (item_id, item_name, naval))| {
            let now = &change.now;
            let before = change.before.as_ref();
            let kind = change_kind(before.is_some(), change.stops());
            let changed = kind == EchoChange::Changed;
            EchoProduction {
                line: now.line.clone(),
                change: kind,
                id: item_id,
                name: item_name,
                factories: now.factories,
                naval,
                designer: designer_name(now.designer.as_deref()),
                name_before: before
                    .filter(|before| changed && before.equipment != now.equipment)
                    .map(|before| items.name(&before.equipment)),
                factories_before: before
                    .filter(|before| changed && before.factories != now.factories)
                    .map(|before| before.factories),
                designer_changed: before
                    .is_some_and(|before| changed && before.designer != now.designer),
            }
        })
        .collect()
}

/// What a focus does to the construction projects, by name, leaving out the projects whose
/// building the catalog has lost.
fn echo_construction(
    changes: &[ConstructionChange],
    buildings: &BuildingCatalog,
    states: &GermanStateCatalog,
) -> Vec<EchoConstruction> {
    let state_name = |id: &str| {
        states
            .get(id)
            .map(|state| state.name.clone())
            .unwrap_or_else(|| id.replace('_', " "))
    };
    changes
        .iter()
        .filter_map(|change| Some((change, buildings.get(&change.now.building)?)))
        .map(|(change, building)| {
            let now = &change.now;
            let kind = change_kind(change.before.is_some(), change.stops());
            let changed = kind == EchoChange::Changed;
            let before = change.before.as_ref().filter(|_| changed);
            EchoConstruction {
                project: now.project.clone(),
                change: kind,
                id: building.id.clone(),
                name: building.name.clone(),
                state: state_name(&now.state),
                levels: now.levels,
                factories: now.factories,
                state_before: before
                    .filter(|before| before.state != now.state)
                    .map(|before| state_name(&before.state)),
                levels_before: before
                    .filter(|before| before.levels != now.levels)
                    .map(|before| before.levels),
                factories_before: before
                    .filter(|before| before.factories != now.factories)
                    .map(|before| before.factories),
            }
        })
        .collect()
}

/// New when nothing ran before, stopped when the focus stops it, changed otherwise.
fn change_kind(was_running: bool, stops: bool) -> EchoChange {
    match (was_running, stops) {
        (false, _) => EchoChange::New,
        (true, true) => EchoChange::Stopped,
        (true, false) => EchoChange::Changed,
    }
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
