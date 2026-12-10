use crate::domain::{
    Catalog, DoctrineCatalog, EquipmentCatalog, GameEventCatalog, StaffCatalog, TechnologyCatalog,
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
}
