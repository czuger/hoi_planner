//! The catalogs and the arithmetic of a plan: pure, no I/O.

mod building;
mod building_catalog;
mod catalog;
mod catalogs;
mod construction_fields;
mod construction_project;
mod doctrine;
mod doctrine_catalog;
mod equipment;
mod equipment_catalog;
mod focus;
mod game_event;
mod game_event_catalog;
mod german_state;
mod german_state_catalog;
mod plan;
mod plan_echo;
mod plan_fields;
mod plan_file;
mod plan_text;
mod production_line;
pub mod rules;
mod schedule;
mod slug;
mod snapshot;
mod staff_catalog;
mod staff_member;
mod technology;
mod technology_catalog;

pub use building::Building;
pub use building_catalog::BuildingCatalog;
pub use catalog::Catalog;
pub use catalogs::Catalogs;
pub use construction_project::{ConstructionChange, ConstructionProject};
pub use doctrine::Doctrine;
pub use doctrine_catalog::DoctrineCatalog;
pub use equipment::Equipment;
pub use equipment_catalog::EquipmentCatalog;
pub use focus::Focus;
pub use game_event::{EventKind, GameEvent};
pub use game_event_catalog::GameEventCatalog;
pub use german_state::GermanState;
pub use german_state_catalog::GermanStateCatalog;
pub use plan::{DRAFT_PLAN_ID, Plan};
pub use plan_echo::{
    EchoChange, EchoConstruction, EchoDoctrine, EchoEvent, EchoProduction, EchoRow, EchoStaff,
    EchoTechnology,
};
pub use plan_fields::{PlanFields, PlanFieldsError, posted_name};
pub use plan_file::{FILE_FORMAT, PlanFile, PlanFileError, VERSION, read_plan_file};
pub use plan_text::plan_text;
pub use production_line::{ProductionChange, ProductionLine, assign_line_ids};
pub use schedule::{ScheduleRow, completion_date, days_for, parse_start, schedule, total_days};
pub use slug::slugify;
pub use snapshot::{Snapshot, SnapshotChange, snapshot_changes};
pub use staff_catalog::StaffCatalog;
pub use staff_member::StaffMember;
pub use technology::Technology;
pub use technology_catalog::TechnologyCatalog;
