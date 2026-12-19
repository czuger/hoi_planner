//! Reading the catalogs out of the wiki pages saved by hand. Pure: nothing is fetched.

mod aircraft_designer_page;
mod condition;
mod construction_page;
mod designer_table;
mod doctrine_page;
mod equipment_box;
mod event_page;
mod focus_link;
mod focus_page;
mod html_table;
mod html_token;
mod html_tree;
mod leaders_page;
mod mutual_exclusion;
mod politics_entry;
mod requirement_list;
mod staff_page;
mod starting_research;
mod starting_technologies;
mod state_list;
mod tank_designer_page;
mod technology_page;
pub(crate) mod text;

pub use aircraft_designer_page::{AircraftDesignerPage, parse_aircraft_designer};
pub use construction_page::parse_buildings;
pub use doctrine_page::{DoctrinePageSource, parse_doctrine_pages};
pub use event_page::{EventPageSource, parse_event_pages};
pub use focus_page::parse_wiki_page;
pub use leaders_page::parse_leaders;
pub use politics_entry::PoliticsEntry;
pub use staff_page::parse_staff;
pub use starting_research::{StartingResearch, parse_starting_research};
pub use starting_technologies::mark_starting;
pub use state_list::parse_german_states;
pub use tank_designer_page::{TankDesignerPage, parse_tank_designer};
pub use technology_page::{TechnologyPageSource, parse_equipment_pages, parse_technology_pages};
