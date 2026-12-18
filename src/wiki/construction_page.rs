use std::sync::LazyLock;

use regex::Regex;

use crate::domain::Building;
use crate::wiki::html_table::{TableRow, section_tree, table_rows, tables};
use crate::wiki::html_tree::{HtmlTree, NodeId};
use crate::wiki::politics_entry::picture_links;
use crate::wiki::text::clean;

// safe: the pattern is a compile-time constant.
static CITATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\[\d+\]").expect("valid regex"));

/// What a cost cell says of a building no factory can build.
const NOT_BUILDABLE: &str = "Cannot be built manually";

/// The page's three tables of buildings: the group each is listed under on the construction
/// screen, the heading it opens with and the one after it.
const SECTIONS: [(&str, &str, &str); 3] = [
    (
        "État",
        r#"id="State_buildings""#,
        r#"id="Shared_buildings""#,
    ),
    (
        "Industrie",
        r#"id="Shared_buildings""#,
        r#"id="Deconstructing""#,
    ),
    (
        "Province",
        r#"id="Province_buildings""#,
        r#"id="Experimental_facilities""#,
    ),
];

/// Reads what civilian factories can build off the Construction page: its state, shared and
/// province buildings, one per row, its id the row's anchor.
///
/// A building the page says cannot be built manually (a dam, canal locks) is left out, and so
/// are the experimental facilities, which a special project builds.
pub fn parse_buildings(markup: &str) -> Vec<Building> {
    let mut buildings = Vec::new();
    for (group, start, end) in SECTIONS {
        let tree = section_tree(markup, start, end);
        for table in tables(&tree) {
            for row in table_rows(&tree, table) {
                if let Some(building) = building(&tree, &row, group, buildings.len()) {
                    buildings.push(building);
                }
            }
        }
    }
    buildings
}

/// One row as a building, or `None` for a row that is not one or cannot be built.
fn building(tree: &HtmlTree, row: &TableRow, group: &str, position: usize) -> Option<Building> {
    let name_cell = column(row, "Name")?;
    let id = tree.parent(name_cell).and_then(|tr| tree.attr(tr, "id"))?;
    let cost = cell_text(
        tree,
        column(row, "Cost").or_else(|| column(row, "Base Cost"))?,
    );
    if cost.contains(NOT_BUILDABLE) {
        return None;
    }
    let (icon, icon_page) = picture_links(tree, column(row, "Icon"));
    Some(Building {
        id: id.to_string(),
        name: cell_text(tree, name_cell),
        icon: icon.unwrap_or_default(),
        icon_page: icon_page.unwrap_or_default(),
        group: group.to_string(),
        cost,
        max_level: cell_text(tree, column(row, "Max level")?),
        position: position as i64,
    })
}

/// The cell under the heading that opens with `name`: the page footnotes its headings.
fn column(row: &TableRow, name: &str) -> Option<NodeId> {
    row.iter()
        .find(|(heading, _)| CITATION.replace_all(heading, "") == name)
        .map(|(_, cell)| *cell)
}

/// A cell's words, single-spaced, its footnote marks dropped.
fn cell_text(tree: &HtmlTree, cell: NodeId) -> String {
    clean(&CITATION.replace_all(&tree.text(cell), ""))
}
