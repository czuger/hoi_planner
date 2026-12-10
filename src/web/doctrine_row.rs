use crate::domain::Doctrine;

/// One row of the doctrine catalog, as the template draws it.
#[derive(Debug, Clone)]
pub struct DoctrineRow {
    /// The doctrine.
    pub doctrine: Doctrine,
    /// Whether a folder heading goes above this row.
    pub opens_folder: bool,
    /// Whether a track heading (or the grand doctrines') goes above this row.
    pub opens_slot: bool,
    /// The slot it fills: `grande` for a grand doctrine, its track otherwise.
    pub slot: String,
    /// The name, lowercased, which is what the search box filters on.
    pub search_name: String,
    /// Its effects and milestones, one per line, for the tooltip.
    pub details: String,
}

/// The folders, in page order.
pub(crate) fn doctrine_folders(doctrines: &[Doctrine]) -> Vec<String> {
    let mut folders: Vec<String> = Vec::new();
    for doctrine in doctrines {
        if !folders.contains(&doctrine.folder) {
            folders.push(doctrine.folder.clone());
        }
    }
    folders
}

/// The catalog as rows, each knowing which headings go above it.
pub(crate) fn doctrine_rows(doctrines: Vec<Doctrine>) -> Vec<DoctrineRow> {
    let mut rows: Vec<DoctrineRow> = Vec::with_capacity(doctrines.len());
    for doctrine in doctrines {
        let slot = slot_of(&doctrine);
        let previous = rows.last();
        let opens_folder = previous.is_none_or(|row| row.doctrine.folder != doctrine.folder);
        let opens_slot = opens_folder || previous.is_none_or(|row| row.slot != slot);
        rows.push(DoctrineRow {
            opens_folder,
            opens_slot,
            search_name: doctrine.name.to_lowercase(),
            details: details(&doctrine),
            slot,
            doctrine,
        });
    }
    rows
}

fn slot_of(doctrine: &Doctrine) -> String {
    doctrine
        .track
        .clone()
        .unwrap_or_else(|| "Grandes doctrines".to_string())
}

/// The name, the effects, the milestones and any restriction, one per line.
fn details(doctrine: &Doctrine) -> String {
    let mut lines = vec![doctrine.name.clone()];
    if let Some(restriction) = &doctrine.restricted_to {
        lines.push(format!("Réservée à : {restriction}"));
    }
    lines.extend(doctrine.effects.iter().map(|effect| format!("• {effect}")));
    if !doctrine.milestones.is_empty() {
        lines.push(format!("Paliers : {}", doctrine.milestones.join(", ")));
    }
    lines.join("\n")
}
