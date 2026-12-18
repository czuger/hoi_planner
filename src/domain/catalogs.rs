use crate::domain::{
    BuildingCatalog, Catalog, DoctrineCatalog, EquipmentCatalog, GameEventCatalog,
    GermanStateCatalog, StaffCatalog, TechnologyCatalog,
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
}
