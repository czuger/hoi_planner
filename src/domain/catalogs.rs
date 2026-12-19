use crate::domain::{
    AircraftDesigner, BuildingCatalog, Catalog, DoctrineCatalog, EquipmentCatalog,
    GameEventCatalog, GermanStateCatalog, ShipDesigner, StaffCatalog, TankDesigner,
    TechnologyCatalog,
};

/// The catalogs a plan is drawn from and named by.
#[derive(Debug, Clone, Default)]
pub struct Catalogs {
    /// The national focuses.
    pub focuses: Catalog,
    /// The research tree.
    pub technologies: TechnologyCatalog,
    /// The staff and designers.
    pub staff: StaffCatalog,
    /// What factories and dockyards can produce, unlocked by the research tree.
    pub equipment: EquipmentCatalog,
    /// The land, naval and air doctrines.
    pub doctrines: DoctrineCatalog,
    /// The German events and decisions.
    pub events: GameEventCatalog,
    /// What civilian factories can build.
    pub buildings: BuildingCatalog,
    /// The states Germany owns at the start, where it builds.
    pub states: GermanStateCatalog,
    /// The tank designer: the chassis, modules and upgrades a design is made of.
    pub tank_designer: TankDesigner,
    /// The aircraft designer: the airframes and modules a design is made of.
    pub aircraft_designer: AircraftDesigner,
    /// The ship designer: the hulls and modules a design is made of.
    pub ship_designer: ShipDesigner,
}
