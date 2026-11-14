use std::collections::HashMap;

use crate::domain::Equipment;

/// The producible items keyed by id, which is how a plan's ids are named, in page order.
#[derive(Debug, Clone, Default)]
pub struct EquipmentCatalog {
    entries: Vec<Equipment>,
    by_id: HashMap<String, usize>,
}

impl EquipmentCatalog {
    /// Builds the lookup from the catalog's list of items, sorted by their place on the page.
    pub fn new(mut equipment: Vec<Equipment>) -> EquipmentCatalog {
        equipment.sort_by_key(|item| item.position);
        let by_id = equipment
            .iter()
            .enumerate()
            .map(|(index, item)| (item.id.clone(), index))
            .collect();
        EquipmentCatalog {
            entries: equipment,
            by_id,
        }
    }

    /// The item with this id, if the catalog has it.
    pub fn get(&self, equipment_id: &str) -> Option<&Equipment> {
        self.by_id
            .get(equipment_id)
            .and_then(|&index| self.entries.get(index))
    }

    /// Whether the catalog has this id.
    pub fn contains(&self, equipment_id: &str) -> bool {
        self.by_id.contains_key(equipment_id)
    }

    /// Every entry, in page order.
    pub fn entries(&self) -> &[Equipment] {
        &self.entries
    }

    /// How many entries there are.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there is none.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
