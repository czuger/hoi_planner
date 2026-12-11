//! The catalogs and the arithmetic of a plan: pure, no I/O.

mod catalog;
mod catalogs;
mod doctrine;
mod doctrine_catalog;
mod equipment;
mod equipment_catalog;
mod focus;
mod game_event;
mod game_event_catalog;
mod plan;
mod plan_echo;
mod plan_fields;
mod plan_file;
mod plan_text;
mod production_change;
mod production_line;
pub mod rules;
mod schedule;
mod slug;
mod staff_catalog;
mod staff_member;
mod technology;
mod technology_catalog;

pub use catalog::Catalog;
pub use catalogs::Catalogs;
pub use doctrine::Doctrine;
pub use doctrine_catalog::DoctrineCatalog;
pub use equipment::Equipment;
pub use equipment_catalog::EquipmentCatalog;
pub use focus::Focus;
pub use game_event::{EventKind, GameEvent};
pub use game_event_catalog::GameEventCatalog;
pub use plan::{DRAFT_PLAN_ID, Plan};
pub use plan_echo::{
    EchoChange, EchoDoctrine, EchoEvent, EchoProduction, EchoRow, EchoStaff, EchoTechnology,
};
pub use plan_fields::{PlanFields, PlanFieldsError, posted_name};
pub use plan_file::{FILE_FORMAT, PlanFile, PlanFileError, VERSION, read_plan_file};
pub use plan_text::plan_text;
pub use production_change::{ProductionChange, assign_line_ids, production_changes};
pub use production_line::ProductionLine;
pub use schedule::{ScheduleRow, completion_date, days_for, parse_start, schedule, total_days};
pub use slug::slugify;
pub use staff_catalog::StaffCatalog;
pub use staff_member::StaffMember;
pub use technology::Technology;
pub use technology_catalog::TechnologyCatalog;
