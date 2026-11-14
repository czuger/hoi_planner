use crate::domain::{Catalog, EquipmentCatalog, StaffCatalog, TechnologyCatalog};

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
}
