use serde::de::DeserializeOwned;

use crate::domain::{
    AircraftDesigner, BuildingCatalog, Catalog, Catalogs, DoctrineCatalog, EquipmentCatalog,
    GameEventCatalog, GermanStateCatalog, ShipDesigner, StaffCatalog, TankDesigner,
    TechnologyCatalog,
};
use crate::error::AppError;

/// A catalog's JSON, compiled into the binary: the app serves it, and needs nothing else.
#[derive(Debug, Clone, Copy)]
struct BundledCatalog {
    /// The file of `data/` it was compiled from.
    file: &'static str,
    /// Its text.
    text: &'static str,
}

/// The focus catalog, `data/focuses.json`.
const BUNDLED_FOCUSES: BundledCatalog = BundledCatalog {
    file: "focuses.json",
    text: include_str!("../../data/focuses.json"),
};

/// The research catalog, `data/technologies.json`.
const BUNDLED_TECHNOLOGIES: BundledCatalog = BundledCatalog {
    file: "technologies.json",
    text: include_str!("../../data/technologies.json"),
};

/// The staff catalog, `data/staff.json`.
const BUNDLED_STAFF: BundledCatalog = BundledCatalog {
    file: "staff.json",
    text: include_str!("../../data/staff.json"),
};

/// The producible items, `data/equipment.json`.
const BUNDLED_EQUIPMENT: BundledCatalog = BundledCatalog {
    file: "equipment.json",
    text: include_str!("../../data/equipment.json"),
};

/// The doctrines, `data/doctrines.json`.
const BUNDLED_DOCTRINES: BundledCatalog = BundledCatalog {
    file: "doctrines.json",
    text: include_str!("../../data/doctrines.json"),
};

/// The events and decisions, `data/events.json`.
const BUNDLED_EVENTS: BundledCatalog = BundledCatalog {
    file: "events.json",
    text: include_str!("../../data/events.json"),
};

/// What civilian factories can build, `data/buildings.json`.
const BUNDLED_BUILDINGS: BundledCatalog = BundledCatalog {
    file: "buildings.json",
    text: include_str!("../../data/buildings.json"),
};

/// The states Germany owns at the start, `data/states.json`.
const BUNDLED_STATES: BundledCatalog = BundledCatalog {
    file: "states.json",
    text: include_str!("../../data/states.json"),
};

/// The tank designer, `data/tank_designer.json`.
const BUNDLED_TANK_DESIGNER: BundledCatalog = BundledCatalog {
    file: "tank_designer.json",
    text: include_str!("../../data/tank_designer.json"),
};

/// The ship designer, `data/ship_designer.json`.
const BUNDLED_SHIP_DESIGNER: BundledCatalog = BundledCatalog {
    file: "ship_designer.json",
    text: include_str!("../../data/ship_designer.json"),
};

/// The aircraft designer, `data/aircraft_designer.json`.
const BUNDLED_AIRCRAFT_DESIGNER: BundledCatalog = BundledCatalog {
    file: "aircraft_designer.json",
    text: include_str!("../../data/aircraft_designer.json"),
};

impl BundledCatalog {
    /// Reads the entries of the catalog.
    ///
    /// # Errors
    /// Fails when the compiled-in JSON is not a list of `T`.
    fn entries<T: DeserializeOwned>(&self) -> Result<Vec<T>, AppError> {
        self.document()
    }

    /// Reads the catalog as one document.
    ///
    /// # Errors
    /// Fails when the compiled-in JSON is not a `T`.
    fn document<T: DeserializeOwned>(&self) -> Result<T, AppError> {
        serde_json::from_str(self.text).map_err(|source| AppError::InvalidCatalogFile {
            path: format!("{} (intégré au binaire)", self.file),
            source,
        })
    }
}

/// The catalogs compiled into the binary, which is what the app serves.
///
/// # Errors
/// Fails when one of them is not a list of what it should hold.
pub fn bundled_catalogs() -> Result<Catalogs, AppError> {
    Ok(Catalogs {
        focuses: Catalog::new(BUNDLED_FOCUSES.entries()?),
        technologies: TechnologyCatalog::new(BUNDLED_TECHNOLOGIES.entries()?),
        staff: StaffCatalog::new(BUNDLED_STAFF.entries()?),
        equipment: EquipmentCatalog::new(BUNDLED_EQUIPMENT.entries()?),
        doctrines: DoctrineCatalog::new(BUNDLED_DOCTRINES.entries()?),
        events: GameEventCatalog::new(BUNDLED_EVENTS.entries()?),
        buildings: BuildingCatalog::new(BUNDLED_BUILDINGS.entries()?),
        states: GermanStateCatalog::new(BUNDLED_STATES.entries()?),
        tank_designer: tank_designer()?,
        aircraft_designer: aircraft_designer()?,
        ship_designer: ship_designer()?,
    })
}

/// The tank designer, its lookups built.
fn tank_designer() -> Result<TankDesigner, AppError> {
    let read: TankDesigner = BUNDLED_TANK_DESIGNER.document()?;
    Ok(TankDesigner::new(read.chassis, read.modules, read.upgrades))
}

/// The aircraft designer, its lookups built.
fn aircraft_designer() -> Result<AircraftDesigner, AppError> {
    let read: AircraftDesigner = BUNDLED_AIRCRAFT_DESIGNER.document()?;
    Ok(AircraftDesigner::new(read.airframes, read.modules))
}

/// The ship designer, its lookups built.
fn ship_designer() -> Result<ShipDesigner, AppError> {
    let read: ShipDesigner = BUNDLED_SHIP_DESIGNER.document()?;
    Ok(ShipDesigner::new(read.hulls, read.modules))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_compiled_in_catalogs_are_read_whole() {
        let catalogs = bundled_catalogs().unwrap();
        assert!(catalogs.focuses.len() > 100);
        assert!(catalogs.technologies.len() > 100);
        assert!(catalogs.staff.len() > 100);
        assert!(catalogs.equipment.len() > 50);
        assert!(catalogs.doctrines.len() > 80);
        assert!(catalogs.events.len() > 150);
        assert!(catalogs.buildings.len() > 10);
        assert!(catalogs.states.len() > 20);
        assert!(catalogs.tank_designer.chassis.len() > 10);
        assert!(catalogs.tank_designer.modules.len() > 50);
        assert!(catalogs.aircraft_designer.airframes.len() > 10);
        assert!(catalogs.aircraft_designer.modules.len() > 50);
        assert!(catalogs.ship_designer.hulls.len() > 15);
        assert!(catalogs.ship_designer.modules.len() > 80);
    }

    #[test]
    fn the_compiled_in_catalogs_keep_the_order_of_the_pages() {
        let catalogs = bundled_catalogs().unwrap();
        let positions: Vec<i64> = catalogs
            .focuses
            .entries()
            .iter()
            .map(|f| f.position)
            .collect();
        assert!(positions.is_sorted());
    }
}
