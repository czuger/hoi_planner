use crate::data_files::DataFiles;
use crate::error::AppError;
use crate::service::data_file::{read_file, write_json};
use crate::wiki::{
    TechnologyPageSource, mark_starting, parse_equipment_pages, parse_starting_research,
    parse_technology_pages,
};

/// What the research pages gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResearchCounts {
    /// The technologies.
    pub technologies: usize,
    /// The producible items they unlock.
    pub equipment: usize,
    /// How many technologies the country starts with, per start year, in page order.
    pub starting: Vec<(i64, usize)>,
    /// The names of the country page's starting research no technology matched.
    pub unknown_starting: Vec<String>,
}

/// Reads the saved research pages into `data/technologies.json` and `data/equipment.json`,
/// which the binary compiles in, flagging the technologies the country page says Germany starts
/// with (`data/politics.html`).
///
/// Both are checked before either is written, so pages that lost their tables change nothing.
///
/// # Errors
/// Fails when a page is missing or unreadable, the pages hold no technology or no item, the
/// country page lists no starting research, or the JSON cannot be written.
pub fn parse_technologies(files: &DataFiles) -> Result<ResearchCounts, AppError> {
    let pages = read_pages(files)?;
    let sources: Vec<TechnologyPageSource<'_>> = pages
        .iter()
        .map(|(domain, markup)| TechnologyPageSource { domain, markup })
        .collect();
    let mut technologies = parse_technology_pages(&sources);
    if technologies.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucune technologie",
        });
    }
    let research = parse_starting_research(&read_file(&files.politics_page)?);
    if research.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucune recherche de départ",
        });
    }
    let unknown_starting = mark_starting(&mut technologies, &research);
    let equipment = parse_equipment_pages(&sources);
    if equipment.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucun équipement",
        });
    }
    write_json(&files.technologies_json, &technologies)?;
    write_json(&files.equipment_json, &equipment)?;
    let starting = research
        .iter()
        .map(|start| {
            let count = technologies
                .iter()
                .filter(|technology| technology.starting.contains(&start.year))
                .count();
            (start.year, count)
        })
        .collect();
    Ok(ResearchCounts {
        technologies: technologies.len(),
        equipment: equipment.len(),
        starting,
        unknown_starting,
    })
}

fn read_pages(files: &DataFiles) -> Result<Vec<(&'static str, String)>, AppError> {
    files
        .technology_pages
        .iter()
        .map(|page| Ok((page.domain, read_file(&page.path)?)))
        .collect()
}
