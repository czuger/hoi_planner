use crate::domain::Doctrine;

/// One row of the doctrine catalog, as the template draws it.
#[derive(Debug, Clone)]
pub struct DoctrineRow {
    /// The doctrine.
    pub doctrine: Doctrine,
    /// The slot it fills: `grande` for a grand doctrine, its track otherwise.
    pub slot: String,
    /// The name, lowercased, which is what the search box filters on.
    pub search_name: String,
    /// Its effects and milestones, one per line, for the tooltip.
    pub details: String,
}

/// The folders, in page order: the doctrine screen's tabs.
pub(crate) fn doctrine_folders(doctrines: &[Doctrine]) -> Vec<String> {
    let mut folders: Vec<String> = Vec::new();
    for doctrine in doctrines {
        if !folders.contains(&doctrine.folder) {
            folders.push(doctrine.folder.clone());
        }
    }
    folders
}

/// The catalog as rows.
pub(crate) fn doctrine_rows(doctrines: Vec<Doctrine>) -> Vec<DoctrineRow> {
    let mut rows: Vec<DoctrineRow> = Vec::with_capacity(doctrines.len());
    for doctrine in doctrines {
        let slot = slot_of(&doctrine);
        rows.push(DoctrineRow {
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
