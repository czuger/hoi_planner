use std::collections::HashMap;

use crate::domain::GameEvent;

/// The events and decisions keyed by id, which is how a plan's ids are named, in page order.
#[derive(Debug, Clone, Default)]
pub struct GameEventCatalog {
    entries: Vec<GameEvent>,
    by_id: HashMap<String, usize>,
}

impl GameEventCatalog {
    /// Builds the lookup from the catalog's list of entries, sorted by their place on the pages.
    pub fn new(mut events: Vec<GameEvent>) -> GameEventCatalog {
        events.sort_by_key(|event| event.position);
        let by_id = events
            .iter()
            .enumerate()
            .map(|(index, event)| (event.id.clone(), index))
            .collect();
        GameEventCatalog {
            entries: events,
            by_id,
        }
    }

    /// The entry with this id, if the catalog has it.
    pub fn get(&self, event_id: &str) -> Option<&GameEvent> {
        self.by_id
            .get(event_id)
            .and_then(|&index| self.entries.get(index))
    }

    /// Whether the catalog has this id.
    pub fn contains(&self, event_id: &str) -> bool {
        self.by_id.contains_key(event_id)
    }

    /// Every entry, in page order.
    pub fn entries(&self) -> &[GameEvent] {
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
