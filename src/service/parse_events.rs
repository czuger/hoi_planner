use crate::data_files::DataFiles;
use crate::domain::{Catalog, EventKind, Focus};
use crate::error::AppError;
use crate::service::data_file::{read_file, write_json};
use crate::wiki::{EventPageSource, parse_event_pages};

/// How many entries the event and decision pages gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventCounts {
    /// The events.
    pub events: usize,
    /// The decisions.
    pub decisions: usize,
}

/// Reads the saved event and decision pages into `data/events.json`, which the binary compiles
/// in.
///
/// The focuses they need are resolved against `data/focuses.json`, so that file is parsed
/// first.
///
/// # Errors
/// Fails when a page or the focus catalog is missing or unreadable, the pages hold no event or
/// no decision, or the JSON cannot be written.
pub fn parse_events(files: &DataFiles) -> Result<EventCounts, AppError> {
    let focuses = focus_catalog(files)?;
    let pages: Vec<(EventKind, &str, String)> = files
        .event_pages
        .iter()
        .map(|page| Ok((page.kind, page.label, read_file(&page.path)?)))
        .collect::<Result<_, AppError>>()?;
    let sources: Vec<EventPageSource<'_>> = pages
        .iter()
        .map(|(kind, label, markup)| EventPageSource {
            kind: *kind,
            label,
            markup,
        })
        .collect();
    let entries = parse_event_pages(&sources, &focuses);
    let count = |kind: EventKind| entries.iter().filter(|entry| entry.kind == kind).count();
    let counts = EventCounts {
        events: count(EventKind::Event),
        decisions: count(EventKind::Decision),
    };
    if counts.events == 0 {
        return Err(AppError::NothingParsed {
            what: "Aucun événement",
        });
    }
    if counts.decisions == 0 {
        return Err(AppError::NothingParsed {
            what: "Aucune décision",
        });
    }
    write_json(&files.events_json, &entries)?;
    Ok(counts)
}

fn focus_catalog(files: &DataFiles) -> Result<Catalog, AppError> {
    let path = &files.focuses_json;
    let focuses: Vec<Focus> =
        serde_json::from_str(&read_file(path)?).map_err(|source| AppError::InvalidCatalogFile {
            path: path.display().to_string(),
            source,
        })?;
    Ok(Catalog::new(focuses))
}
