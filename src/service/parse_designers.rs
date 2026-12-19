use crate::data_files::DataFiles;
use crate::domain::{Technology, TechnologyCatalog};
use crate::error::AppError;
use crate::service::data_file::{read_file, write_json};
use crate::wiki::text::extend_unique;
use crate::wiki::{parse_aircraft_designer, parse_ship_designer, parse_tank_designer};

/// What the designer pages gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignerCounts {
    /// The tank chassis.
    pub chassis: usize,
    /// The tank modules.
    pub modules: usize,
    /// The airframes.
    pub airframes: usize,
    /// The aircraft modules.
    pub air_modules: usize,
    /// The hulls.
    pub hulls: usize,
    /// The ship modules.
    pub ship_modules: usize,
    /// The prerequisites no technology answers to, which were dropped.
    pub unknown: Vec<String>,
}

/// Reads the saved tank, aircraft and ship designer pages into `data/tank_designer.json`,
/// `data/aircraft_designer.json` and `data/ship_designer.json`, which the binary compiles in, their prerequisites resolved
/// against `data/technologies.json` (so `parse-technologies` comes first).
///
/// # Errors
/// Fails when a file is missing or unreadable, a page gives no frame or no module, or a file
/// cannot be written; no file is written then.
pub fn parse_designers(files: &DataFiles) -> Result<DesignerCounts, AppError> {
    let technologies = technology_catalog(files)?;
    let page = parse_tank_designer(&read_file(&files.tank_designer_page)?, &technologies);
    if page.designer.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucun châssis ou module de char",
        });
    }
    let air = parse_aircraft_designer(&read_file(&files.aircraft_designer_page)?, &technologies);
    if air.designer.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucune cellule ou module d'avion",
        });
    }
    let sea = parse_ship_designer(&read_file(&files.ship_designer_page)?, &technologies);
    if sea.designer.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucune coque ou module de navire",
        });
    }
    write_json(&files.tank_designer_json, &page.designer)?;
    write_json(&files.aircraft_designer_json, &air.designer)?;
    write_json(&files.ship_designer_json, &sea.designer)?;
    let mut unknown = page.unknown;
    extend_unique(&mut unknown, air.unknown);
    extend_unique(&mut unknown, sea.unknown);
    Ok(DesignerCounts {
        chassis: page.designer.chassis.len(),
        modules: page.designer.modules.len(),
        airframes: air.designer.airframes.len(),
        air_modules: air.designer.modules.len(),
        hulls: sea.designer.hulls.len(),
        ship_modules: sea.designer.modules.len(),
        unknown,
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
