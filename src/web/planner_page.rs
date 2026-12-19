use askama::Template;

use crate::domain::rules::{DEFAULT_DAYS_PER_FOCUS, DEFAULT_START_TEXT, LONG_DAYS, SHORT_DAYS};
use crate::domain::{Building, GermanState, Plan, StaffMember};
use crate::error::AppError;
use crate::web::app_state::AppState;
use crate::web::doctrine_row::{DoctrineRow, doctrine_folders, doctrine_rows};
use crate::web::equipment_row::{EquipmentRow, equipment_rows};
use crate::web::event_row::{EventRow, event_rows};
use crate::web::focus_row::{FocusRow, focus_rows, focus_texts_json, unique_sections};
use crate::web::staff_row::{StaffRow, staff_rows};
use crate::web::technology_row::{TechnologyRow, technology_rows, unique_domains};

/// One saved plan, as the dropdown offers it.
#[derive(Debug, Clone)]
pub struct SavedPlanOption {
    /// The plan's id.
    pub id: String,
    /// The plan's name.
    pub name: String,
    /// How many focuses it holds.
    pub focus_count: usize,
}

/// What the page is drawn from besides the catalogs: the saved plans and the draft.
///
/// Empty, it is the page drawn when the database could not be read.
#[derive(Debug, Clone, Default)]
pub struct PlannerData {
    /// The saved plans.
    pub plans: Vec<Plan>,
    /// The plan being built, if any.
    pub draft: Option<Plan>,
}

/// The one page: the catalogs on the left, in tabs, and on the right the plan being built,
/// one line per focus with its technologies, its staff, its production lines, its construction
/// projects, its doctrines, its events and decisions, and its comments.
///
/// The catalogs are rendered here (rows that never change between requests, which the browser
/// filters); the plan is edited in the browser and posted as JSON.
#[derive(Template)]
#[template(path = "planner.html")]
pub struct PlannerPage {
    /// The focus catalog.
    pub rows: Vec<FocusRow>,
    /// Every focus's description and effects, `{focus id: {description, effects}}`, shown
    /// when a focus is hovered.
    pub focus_texts_json: String,
    /// The branches, in page order.
    pub sections: Vec<String>,
    /// The research catalog, which the research screen draws as a tree.
    pub tech_rows: Vec<TechnologyRow>,
    /// The research areas, in page order: the research screen's tabs.
    pub domains: Vec<String>,
    /// The staff catalog, designers left out: the recruitment screen's members.
    pub staff_rows: Vec<StaffRow>,
    /// The designers, which a technology is tagged with and a production line run by, rather
    /// than a line hiring them; handed over in a hidden list of their own.
    pub designer_rows: Vec<StaffRow>,
    /// The tank designer as JSON, its chassis, modules and upgrades, which the design screen
    /// draws from.
    pub tank_designer_json: String,
    /// The aircraft designer as JSON, its airframes and modules, which the design screen draws
    /// from.
    pub aircraft_designer_json: String,
    /// The ship designer as JSON, its hulls and modules, which the design screen draws from.
    pub ship_designer_json: String,
    /// The production catalog.
    pub equipment_rows: Vec<EquipmentRow>,
    /// What civilian factories can build, in page order.
    pub buildings: Vec<Building>,
    /// The states Germany owns at the start, where it builds.
    pub states: Vec<GermanState>,
    /// The doctrine catalog.
    pub doctrine_rows: Vec<DoctrineRow>,
    /// The doctrine folders, in page order: the doctrine screen's tabs.
    pub doctrine_folders: Vec<String>,
    /// The event and decision catalog.
    pub event_rows: Vec<EventRow>,
    /// The saved plans.
    pub plans: Vec<SavedPlanOption>,
    /// The plan being built as JSON, `{}` when there is none.
    pub draft_json: String,
    /// What went wrong, if anything: one sentence each.
    pub errors: Vec<String>,
    /// What the database is called on screen.
    pub database_name: String,
    /// The date the start field shows at first.
    pub default_start: &'static str,
    /// What an unmarked focus costs.
    pub default_days: i64,
    /// The short term.
    pub short_days: i64,
    /// The long term.
    pub long_days: i64,
}

impl PlannerPage {
    /// Prepares the page from the state's catalogs and what was read from the database.
    ///
    /// # Errors
    /// Fails if a value cannot be written as JSON.
    pub fn new(
        state: &AppState,
        data: PlannerData,
        errors: Vec<String>,
    ) -> Result<PlannerPage, AppError> {
        let draft_json = match &data.draft {
            Some(plan) => serde_json::to_string(plan)?,
            None => "{}".to_string(),
        };
        let catalogs = &state.catalogs;
        let focuses = catalogs.focuses.entries();
        let technologies = catalogs.technologies.entries();
        let (designers, staff): (Vec<StaffMember>, Vec<StaffMember>) = catalogs
            .staff
            .entries()
            .iter()
            .cloned()
            .partition(StaffMember::is_designer);
        Ok(PlannerPage {
            sections: unique_sections(focuses),
            focus_texts_json: focus_texts_json(focuses)?,
            rows: focus_rows(focuses.to_vec())?,
            domains: unique_domains(technologies),
            tech_rows: technology_rows(technologies.to_vec())?,
            staff_rows: staff_rows(staff)?,
            designer_rows: staff_rows(designers)?,
            tank_designer_json: serde_json::to_string(&catalogs.tank_designer)?,
            aircraft_designer_json: serde_json::to_string(&catalogs.aircraft_designer)?,
            ship_designer_json: serde_json::to_string(&catalogs.ship_designer)?,
            equipment_rows: equipment_rows(catalogs.equipment.entries().to_vec()),
            buildings: catalogs.buildings.entries().to_vec(),
            states: catalogs.states.entries().to_vec(),
            doctrine_folders: doctrine_folders(catalogs.doctrines.entries()),
            doctrine_rows: doctrine_rows(catalogs.doctrines.entries().to_vec()),
            event_rows: event_rows(catalogs.events.entries().to_vec())?,
            plans: data.plans.into_iter().map(saved_option).collect(),
            draft_json,
            errors,
            database_name: state.database_name.clone(),
            default_start: DEFAULT_START_TEXT,
            default_days: DEFAULT_DAYS_PER_FOCUS,
            short_days: SHORT_DAYS,
            long_days: LONG_DAYS,
        })
    }
}

fn saved_option(plan: Plan) -> SavedPlanOption {
    SavedPlanOption {
        focus_count: plan.focus_ids.len(),
        id: plan.id,
        name: plan.name,
    }
}
