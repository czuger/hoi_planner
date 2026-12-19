//! Use cases: what a route or a command asks of the catalogs and the plans.

mod bundled_catalog;
mod data_file;
mod draft;
mod parse_construction;
mod parse_designers;
mod parse_doctrines;
mod parse_events;
mod parse_focuses;
mod parse_politics;
mod parse_technologies;
mod plan_download;
mod save_plan;

pub use bundled_catalog::bundled_catalogs;
pub use draft::{clear_draft, load_draft, save_draft};
pub use parse_construction::{ConstructionCounts, parse_construction};
pub use parse_designers::{DesignerCounts, parse_designers};
pub use parse_doctrines::parse_doctrines;
pub use parse_events::{EventCounts, parse_events};
pub use parse_focuses::parse_focuses;
pub use parse_politics::{PoliticsCounts, parse_politics};
pub use parse_technologies::{ResearchCounts, parse_technologies};
pub use plan_download::PlanDownload;
pub use save_plan::save_plan;
