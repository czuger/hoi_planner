use std::collections::BTreeMap;

use serde::Serialize;

use crate::domain::Focus;
use crate::error::AppError;

/// One row of the catalog, as the template draws it.
#[derive(Debug, Clone)]
pub struct FocusRow {
    /// The focus.
    pub focus: Focus,
    /// Whether a branch heading goes above this row.
    pub opens_section: bool,
    /// The name, lowercased, which is what the search box filters on.
    pub search_name: String,
    /// `requires` as JSON, read once by `app.js`.
    pub requires_json: String,
    /// `excludes` as JSON, read once by `app.js`.
    pub excludes_json: String,
}

/// The branches of the focus tree, in page order.
pub(crate) fn unique_sections(focuses: &[Focus]) -> Vec<String> {
    let mut sections: Vec<String> = Vec::new();
    for focus in focuses {
        if !sections.contains(&focus.section) {
            sections.push(focus.section.clone());
        }
    }
    sections
}

/// The focus catalog as rows, each knowing whether a branch heading goes above it.
pub(crate) fn focus_rows(focuses: Vec<Focus>) -> Result<Vec<FocusRow>, AppError> {
    let mut rows: Vec<FocusRow> = Vec::with_capacity(focuses.len());
    for focus in focuses {
        let opens_section = rows
            .last()
            .is_none_or(|previous| previous.focus.section != focus.section);
        rows.push(FocusRow {
            opens_section,
            search_name: focus.name.to_lowercase(),
            requires_json: serde_json::to_string(&focus.requires)?,
            excludes_json: serde_json::to_string(&focus.excludes)?,
            focus,
        });
    }
    Ok(rows)
}

/// What the page shows when a focus is hovered: its description and its effects.
#[derive(Debug, Serialize)]
struct FocusText<'a> {
    #[serde(skip_serializing_if = "str::is_empty")]
    description: &'a str,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    effects: &'a [String],
}

/// Every focus's text as one JSON object keyed by focus id, handed to the page once rather
/// than on each of its rows; a focus with neither is left out.
pub(crate) fn focus_texts_json(focuses: &[Focus]) -> Result<String, AppError> {
    let texts: BTreeMap<&str, FocusText> = focuses
        .iter()
        .filter(|focus| !focus.description.is_empty() || !focus.effects.is_empty())
        .map(|focus| {
            let text = FocusText {
                description: &focus.description,
                effects: &focus.effects,
            };
            (focus.id.as_str(), text)
        })
        .collect();
    Ok(serde_json::to_string(&texts)?)
}
