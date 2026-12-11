use crate::domain::StaffMember;
use crate::error::AppError;

/// One row of the staff catalog, as the template draws it.
#[derive(Debug, Clone)]
pub struct StaffRow {
    /// The member.
    pub member: StaffMember,
    /// The name, lowercased, which is what the search box filters on.
    pub search_name: String,
    /// `requires` as JSON, read once by `staff.js`.
    pub requires_json: String,
    /// `excludes` as JSON, read once by `staff.js`.
    pub excludes_json: String,
}

/// The catalog as rows.
pub(crate) fn staff_rows(staff: Vec<StaffMember>) -> Result<Vec<StaffRow>, AppError> {
    let mut rows: Vec<StaffRow> = Vec::with_capacity(staff.len());
    for member in staff {
        rows.push(StaffRow {
            search_name: member.name.to_lowercase(),
            requires_json: serde_json::to_string(&member.requires)?,
            excludes_json: serde_json::to_string(&member.excludes)?,
            member,
        });
    }
    Ok(rows)
}
