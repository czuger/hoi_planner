//! What the designer pages' tables share: rows read by their headings, costs, anchors, and
//! prerequisites resolved against the research tree.

use std::sync::LazyLock;

use regex::Regex;

use crate::domain::TechnologyCatalog;
use crate::wiki::html_table::{TableRow, table_rows, tables};
use crate::wiki::html_tree::{HtmlTree, NodeId};
use crate::wiki::technology_page::prerequisites;
use crate::wiki::text::{clean, extend_unique};

// safe: the patterns are compile-time constants.
static CITATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\[\d+\]").expect("valid regex"));
pub(crate) static NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[+-]?\d+(?:\.\d+)?").expect("valid regex"));

/// A prerequisite on the special projects page, which the research tree does not carry.
const SPECIAL_PROJECT_LINK: &str = "/Special_project#";

/// The research tree a page's Prerequisites cells are resolved against, and the anchors no
/// technology answered to.
pub(crate) struct Research<'a> {
    technologies: &'a TechnologyCatalog,
    pub(crate) unknown: Vec<String>,
}

impl<'a> Research<'a> {
    pub(crate) fn new(technologies: &'a TechnologyCatalog) -> Research<'a> {
        Research {
            technologies,
            unknown: Vec::new(),
        }
    }

    /// A Prerequisites cell as groups of technology ids, `None` when it names something but no
    /// technology the tree has: the module belongs to another country, or to research the
    /// saved pages do not carry.
    pub(crate) fn requires(
        &mut self,
        tree: &HtmlTree,
        cell: Option<NodeId>,
    ) -> Option<Vec<Vec<String>>> {
        let (groups, _) = prerequisites(tree, cell);
        let said = cell.map(|c| cell_text(tree, c)).unwrap_or_default();
        if groups.is_empty() && !said.is_empty() && said != "–" && said != "-" {
            return None;
        }
        let named = !groups.is_empty();
        let resolved: Vec<Vec<String>> = groups
            .into_iter()
            .map(|group| {
                group
                    .into_iter()
                    .filter_map(|anchor| self.technology(&anchor))
                    .collect::<Vec<_>>()
            })
            .filter(|group| !group.is_empty())
            .collect();
        // Technologies were named and none is known: it would otherwise need nothing at all.
        if named && resolved.is_empty() {
            return None;
        }
        Some(resolved)
    }

    /// The technology an anchor names, matched case-insensitively; one none answers to is
    /// kept in `unknown`.
    pub(crate) fn technology(&mut self, anchor: &str) -> Option<String> {
        if self.technologies.contains(anchor) {
            return Some(anchor.to_string());
        }
        let found = self
            .technologies
            .entries()
            .iter()
            .find(|technology| technology.id.eq_ignore_ascii_case(anchor))
            .map(|technology| technology.id.clone());
        if found.is_none() {
            extend_unique(&mut self.unknown, [anchor.to_string()]);
        }
        found
    }
}

pub(crate) fn anchor(id: &str) -> String {
    format!(r#"id="{id}""#)
}

/// The rows of a section's tables, the navigation boxes' included, which have no name column.
pub(crate) fn rows(tree: &HtmlTree) -> Vec<TableRow> {
    tables(tree)
        .into_iter()
        .flat_map(|table| table_rows(tree, table))
        .collect()
}

/// The cell under the heading named `name`: the page footnotes some headings.
pub(crate) fn column(row: &TableRow, name: &str) -> Option<NodeId> {
    row.iter()
        .find(|(heading, _)| CITATION.replace_all(heading, "") == name)
        .map(|(_, cell)| *cell)
}

pub(crate) fn cell_text(tree: &HtmlTree, cell: NodeId) -> String {
    clean(&CITATION.replace_all(&tree.text(cell), ""))
}

/// The row's anchor, on the row or on a mark in its name cell, or the name underscored when it
/// has none.
pub(crate) fn row_id(tree: &HtmlTree, name_cell: NodeId, name: &str) -> String {
    tree.parent(name_cell)
        .and_then(|tr| tree.attr(tr, "id"))
        .or_else(|| {
            tree.find(name_cell, "span")
                .into_iter()
                .find_map(|span| tree.attr(span, "id"))
        })
        .map(str::to_string)
        .unwrap_or_else(|| name.replace(' ', "_"))
}

/// A cost cell as what it adds and the percent it changes the cost by: `10, +50%`, `2`, `–20%`.
pub(crate) fn cost(tree: &HtmlTree, cell: NodeId) -> (f64, f64) {
    let text = cell_text(tree, cell).replace(['–', '−'], "-");
    let mut flat = 0.0;
    let mut percent = 0.0;
    for part in text.split(',') {
        let Some(number) = NUMBER
            .find(part)
            .and_then(|n| n.as_str().parse::<f64>().ok())
        else {
            continue;
        };
        if part.contains('%') {
            percent += number;
        } else {
            flat += number;
        }
    }
    (flat, percent)
}

/// The special project a Prerequisites cell names, by its link's words; empty when none.
pub(crate) fn special_project(tree: &HtmlTree, cell: Option<NodeId>) -> String {
    let Some(cell) = cell else {
        return String::new();
    };
    tree.find(cell, "a")
        .into_iter()
        .filter(|link| {
            tree.attr(*link, "href")
                .is_some_and(|href| href.starts_with(SPECIAL_PROJECT_LINK))
        })
        .map(|link| clean(&tree.text(link)))
        .find(|words| !words.is_empty())
        .unwrap_or_default()
}
