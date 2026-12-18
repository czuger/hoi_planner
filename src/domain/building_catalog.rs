use std::collections::HashMap;

use crate::domain::Building;

/// The buildings keyed by id, which is how a plan's ids are named, in page order.
#[derive(Debug, Clone, Default)]
pub struct BuildingCatalog {
    entries: Vec<Building>,
    by_id: HashMap<String, usize>,
}

impl BuildingCatalog {
    /// Builds the lookup from the catalog's list of buildings, sorted by their place on the page.
    pub fn new(mut buildings: Vec<Building>) -> BuildingCatalog {
        buildings.sort_by_key(|entry| entry.position);
        let by_id = buildings
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.id.clone(), index))
            .collect();
        BuildingCatalog {
            entries: buildings,
            by_id,
        }
    }

    /// The entry with this id, if the catalog has it.
    pub fn get(&self, building_id: &str) -> Option<&Building> {
        self.by_id
            .get(building_id)
            .and_then(|&index| self.entries.get(index))
    }

    /// Whether the catalog has this id.
    pub fn contains(&self, building_id: &str) -> bool {
        self.by_id.contains_key(building_id)
    }

    /// Every entry, in page order.
    pub fn entries(&self) -> &[Building] {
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
