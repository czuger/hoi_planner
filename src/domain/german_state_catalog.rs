use std::collections::HashMap;

use crate::domain::GermanState;

/// Germany's states keyed by id, which is how a plan's ids are named, in page order.
#[derive(Debug, Clone, Default)]
pub struct GermanStateCatalog {
    entries: Vec<GermanState>,
    by_id: HashMap<String, usize>,
}

impl GermanStateCatalog {
    /// Builds the lookup from the catalog's list of states, sorted by their place on the page.
    pub fn new(mut states: Vec<GermanState>) -> GermanStateCatalog {
        states.sort_by_key(|entry| entry.position);
        let by_id = states
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.id.clone(), index))
            .collect();
        GermanStateCatalog {
            entries: states,
            by_id,
        }
    }

    /// The entry with this id, if the catalog has it.
    pub fn get(&self, state_id: &str) -> Option<&GermanState> {
        self.by_id
            .get(state_id)
            .and_then(|&index| self.entries.get(index))
    }

    /// Whether the catalog has this id.
    pub fn contains(&self, state_id: &str) -> bool {
        self.by_id.contains_key(state_id)
    }

    /// Every entry, in page order.
    pub fn entries(&self) -> &[GermanState] {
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
