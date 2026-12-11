use crate::domain::Technology;
use crate::error::AppError;

/// One technology as the template hands it to the research screen, which draws the tree from it.
#[derive(Debug, Clone)]
pub struct TechnologyRow {
    /// The technology.
    pub technology: Technology,
    /// The name, lowercased, which is what the search box filters on.
    pub search_name: String,
    /// `requires` as JSON, read once by `technologies.js`.
    pub requires_json: String,
    /// `excludes` as JSON, read once by `technologies.js`.
    pub excludes_json: String,
    /// The year, empty for a secret tech.
    pub year_text: String,
    /// The research time in days, empty when the page gives none.
    pub days_text: String,
    /// The start years Germany has it from the beginning in, space-separated.
    pub starting_text: String,
}

/// The research areas, in page order.
pub(crate) fn unique_domains(technologies: &[Technology]) -> Vec<String> {
    let mut domains: Vec<String> = Vec::new();
    for technology in technologies {
        if !domains.contains(&technology.domain) {
            domains.push(technology.domain.clone());
        }
    }
    domains
}

/// The catalog as rows, in page order.
pub(crate) fn technology_rows(
    technologies: Vec<Technology>,
) -> Result<Vec<TechnologyRow>, AppError> {
    let mut rows: Vec<TechnologyRow> = Vec::with_capacity(technologies.len());
    for technology in technologies {
        rows.push(TechnologyRow {
            search_name: technology.name.to_lowercase(),
            requires_json: serde_json::to_string(&technology.requires)?,
            excludes_json: serde_json::to_string(&technology.excludes)?,
            year_text: technology
                .year
                .map(|year| year.to_string())
                .unwrap_or_default(),
            starting_text: technology
                .starting
                .iter()
                .map(i64::to_string)
                .collect::<Vec<String>>()
                .join(" "),
            days_text: technology
                .base_days
                .map(|days| days.to_string())
                .unwrap_or_default(),
            technology,
        });
    }
    Ok(rows)
}
