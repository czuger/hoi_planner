use crate::domain::{EventKind, GameEvent};
use crate::error::AppError;

/// One row of the event and decision catalog, as the template draws it.
#[derive(Debug, Clone)]
pub struct EventRow {
    /// The event or decision.
    pub event: GameEvent,
    /// `event` or `decision`: the event screen's tab.
    pub kind: &'static str,
    /// The name, lowercased, which is what the search box filters on.
    pub search_name: String,
    /// `requires` as JSON, read once by `events.js`.
    pub requires_json: String,
    /// `options` as JSON, read once by `events.js`.
    pub options_json: String,
}

/// The catalog as rows.
pub(crate) fn event_rows(events: Vec<GameEvent>) -> Result<Vec<EventRow>, AppError> {
    let mut rows: Vec<EventRow> = Vec::with_capacity(events.len());
    for event in events {
        rows.push(EventRow {
            kind: match event.kind {
                EventKind::Event => "event",
                EventKind::Decision => "decision",
            },
            search_name: event.name.to_lowercase(),
            requires_json: serde_json::to_string(&event.requires)?,
            options_json: serde_json::to_string(&event.options)?,
            event,
        });
    }
    Ok(rows)
}
