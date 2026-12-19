use crate::data_files::DataFiles;
use crate::domain::{Technology, TechnologyCatalog};
use crate::error::AppError;
use crate::service::data_file::{read_file, write_json};
use crate::wiki::parse_tank_designer;

/// What the designer pages gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignerCounts {
    /// The tank chassis.
    pub chassis: usize,
    /// The tank modules.
    pub modules: usize,
    /// The prerequisites no technology answers to, which were dropped.
    pub unknown: Vec<String>,
}

/// Reads the saved tank designer page into `data/tank_designer.json`, which the binary compiles
/// in, its prerequisites resolved against `data/technologies.json` (so `parse-technologies`
/// comes first).
///
/// # Errors
/// Fails when a file is missing or unreadable, the page gives no chassis or no module, or the
/// file cannot be written.
pub fn parse_designers(files: &DataFiles) -> Result<DesignerCounts, AppError> {
    let technologies = technology_catalog(files)?;
    let page = parse_tank_designer(&read_file(&files.tank_designer_page)?, &technologies);
    if page.designer.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucun châssis ou module de char",
        });
    }
    write_json(&files.tank_designer_json, &page.designer)?;
    Ok(DesignerCounts {
        chassis: page.designer.chassis.len(),
        modules: page.designer.modules.len(),
        unknown: page.unknown,
    })
}

fn technology_catalog(files: &DataFiles) -> Result<TechnologyCatalog, AppError> {
    let path = &files.technologies_json;
    let technologies: Vec<Technology> =
        serde_json::from_str(&read_file(path)?).map_err(|source| AppError::InvalidCatalogFile {
            path: path.display().to_string(),
            source,
        })?;
    Ok(TechnologyCatalog::new(technologies))
}
