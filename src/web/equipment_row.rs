use crate::domain::Equipment;

/// One row of the production catalog, as the template draws it.
#[derive(Debug, Clone)]
pub struct EquipmentRow {
    /// The item.
    pub item: Equipment,
    /// Whether a research-area heading goes above this row.
    pub opens_domain: bool,
    /// The name, lowercased, which is what the search box filters on.
    pub search_name: String,
    /// The cost as the page writes numbers, `0,43`.
    pub cost_text: String,
}

/// The research areas the items come from, in page order.
pub(crate) fn equipment_domains(equipment: &[Equipment]) -> Vec<String> {
    let mut domains: Vec<String> = Vec::new();
    for item in equipment {
        if !domains.contains(&item.domain) {
            domains.push(item.domain.clone());
        }
    }
    domains
}

/// The catalog as rows, each knowing whether a heading goes above it.
pub(crate) fn equipment_rows(equipment: Vec<Equipment>) -> Vec<EquipmentRow> {
    let mut rows: Vec<EquipmentRow> = Vec::with_capacity(equipment.len());
    for item in equipment {
        let opens_domain = rows
            .last()
            .is_none_or(|previous| previous.item.domain != item.domain);
        rows.push(EquipmentRow {
            opens_domain,
            search_name: item.name.to_lowercase(),
            cost_text: french_number(item.cost),
            item,
        });
    }
    rows
}

/// Two decimals at most, no trailing zero, and a decimal comma.
fn french_number(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cost_is_written_with_a_decimal_comma_and_no_trailing_zero() {
        assert_eq!(french_number(0.43), "0,43");
        assert_eq!(french_number(3.2), "3,2");
        assert_eq!(french_number(2094.0), "2094");
        assert_eq!(french_number(20.5), "20,5");
    }
}
