use crate::domain::{EventKind, GameEvent};
use crate::error::AppError;

/// One row of the event and decision catalog, as the template draws it.
#[derive(Debug, Clone)]
pub struct EventRow {
    /// The event or decision.
    pub event: GameEvent,
    /// Whether a section heading goes above this row.
    pub opens_section: bool,
    /// `event` or `decision`, which the kind filter reads.
    pub kind: &'static str,
    /// The name, lowercased, which is what the search box filters on.
    pub search_name: String,
    /// `requires` as JSON, read once by `events.js`.
    pub requires_json: String,
    /// `options` as JSON, read once by `events.js`.
    pub options_json: String,
}

/// The sections (event pages and decision categories), in page order.
pub(crate) fn event_sections(events: &[GameEvent]) -> Vec<String> {
    let mut sections: Vec<String> = Vec::new();
    for event in events {
        if !sections.contains(&event.section) {
            sections.push(event.section.clone());
        }
    }
    sections
}

/// The catalog as rows, each knowing whether a section heading goes above it.
pub(crate) fn event_rows(events: Vec<GameEvent>) -> Result<Vec<EventRow>, AppError> {
    let mut rows: Vec<EventRow> = Vec::with_capacity(events.len());
    for event in events {
        let opens_section = rows
            .last()
            .is_none_or(|previous| previous.event.section != event.section);
        rows.push(EventRow {
            opens_section,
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
