use crate::data_files::DataFiles;
use crate::error::AppError;
use crate::service::data_file::{read_file, write_json};
use crate::wiki::{parse_buildings, parse_german_states};

/// How many entries the construction pages gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstructionCounts {
    /// What civilian factories can build.
    pub buildings: usize,
    /// The states Germany owns at the start.
    pub states: usize,
}

/// Reads the saved Construction page and list of states into `data/buildings.json` and
/// `data/states.json`, which the binary compiles in.
///
/// Both are checked before either is written, so a page that lost its tables changes nothing.
///
/// # Errors
/// Fails when a page is missing or unreadable, holds nothing to read, or a file cannot be
/// written.
pub fn parse_construction(files: &DataFiles) -> Result<ConstructionCounts, AppError> {
    let buildings = parse_buildings(&read_file(&files.construction_page)?);
    if buildings.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucun bâtiment",
        });
    }
    let states = parse_german_states(&read_file(&files.states_page)?);
    if states.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucun État allemand",
        });
    }
    write_json(&files.buildings_json, &buildings)?;
    write_json(&files.states_json, &states)?;
    Ok(ConstructionCounts {
        buildings: buildings.len(),
        states: states.len(),
    })
}
