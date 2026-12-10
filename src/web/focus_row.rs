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
