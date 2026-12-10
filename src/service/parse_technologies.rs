use crate::data_files::DataFiles;
use crate::error::AppError;
use crate::service::data_file::{read_file, write_json};
use crate::wiki::{TechnologyPageSource, parse_equipment_pages, parse_technology_pages};

/// How many entries the research pages gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResearchCounts {
    /// The technologies.
    pub technologies: usize,
    /// The producible items they unlock.
    pub equipment: usize,
}

/// Reads the saved research pages into `data/technologies.json` and `data/equipment.json`,
/// which the binary compiles in.
///
/// Both are checked before either is written, so pages that lost their tables change nothing.
///
/// # Errors
/// Fails when a page is missing or unreadable, the pages hold no technology or no item, or the
/// JSON cannot be written.
pub fn parse_technologies(files: &DataFiles) -> Result<ResearchCounts, AppError> {
    let pages = read_pages(files)?;
    let sources: Vec<TechnologyPageSource<'_>> = pages
        .iter()
        .map(|(domain, markup)| TechnologyPageSource { domain, markup })
        .collect();
    let technologies = parse_technology_pages(&sources);
    if technologies.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucune technologie",
        });
    }
    let equipment = parse_equipment_pages(&sources);
    if equipment.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucun équipement",
        });
    }
    write_json(&files.technologies_json, &technologies)?;
    write_json(&files.equipment_json, &equipment)?;
    Ok(ResearchCounts {
        technologies: technologies.len(),
        equipment: equipment.len(),
    })
}

fn read_pages(files: &DataFiles) -> Result<Vec<(&'static str, String)>, AppError> {
    files
        .technology_pages
        .iter()
        .map(|page| Ok((page.domain, read_file(&page.path)?)))
        .collect()
}
