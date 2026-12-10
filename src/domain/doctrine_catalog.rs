use std::collections::HashMap;

use crate::domain::Doctrine;

/// The doctrines keyed by id, which is how a plan's ids are named, in page order.
#[derive(Debug, Clone, Default)]
pub struct DoctrineCatalog {
    entries: Vec<Doctrine>,
    by_id: HashMap<String, usize>,
}

impl DoctrineCatalog {
    /// Builds the lookup from the catalog's list of doctrines, sorted by their place on the pages.
    pub fn new(mut doctrines: Vec<Doctrine>) -> DoctrineCatalog {
        doctrines.sort_by_key(|doctrine| doctrine.position);
        let by_id = doctrines
            .iter()
            .enumerate()
            .map(|(index, doctrine)| (doctrine.id.clone(), index))
            .collect();
        DoctrineCatalog {
            entries: doctrines,
            by_id,
        }
    }

    /// The doctrine with this id, if the catalog has it.
    pub fn get(&self, doctrine_id: &str) -> Option<&Doctrine> {
        self.by_id
            .get(doctrine_id)
            .and_then(|&index| self.entries.get(index))
    }

    /// Whether the catalog has this id.
    pub fn contains(&self, doctrine_id: &str) -> bool {
        self.by_id.contains_key(doctrine_id)
    }

    /// Every entry, in page order.
    pub fn entries(&self) -> &[Doctrine] {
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
