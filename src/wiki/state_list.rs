use std::collections::HashMap;

use crate::domain::GermanState;
use crate::wiki::html_tree::{HtmlTree, NodeId, ROOT};
use crate::wiki::text::{clean, leading_digits};

/// The country whose states are kept.
const OWNER: &str = "German Reich";

/// Reads the states Germany owns at the start off the list of states.
///
/// The page is one table, a state a row. Its counts are headed by pictures (infrastructure,
/// building slots, factories), so a heading is named by its words or, failing those, by its
/// link's title.
pub fn parse_german_states(markup: &str) -> Vec<GermanState> {
    let tree = HtmlTree::parse(markup);
    let Some(&table) = tree.find(ROOT, "table").first() else {
        return Vec::new();
    };
    let rows = tree.find(table, "tr");
    let Some((head, body)) = rows.split_first() else {
        return Vec::new();
    };
    let columns: HashMap<String, usize> = cells(&tree, *head)
        .into_iter()
        .enumerate()
        .map(|(index, cell)| (heading(&tree, cell), index))
        .collect();
    body.iter()
        .filter_map(|tr| german_state(&tree, &cells(&tree, *tr), &columns))
        .enumerate()
        .map(|(position, state)| GermanState {
            position: position as i64,
            ..state
        })
        .collect()
}

/// One row as a state, or `None` when Germany does not own it or a count is missing.
fn german_state(
    tree: &HtmlTree,
    row: &[NodeId],
    columns: &HashMap<String, usize>,
) -> Option<GermanState> {
    let text = |name: &str| Some(clean(&tree.text(*row.get(*columns.get(name)?)?)));
    let count = |name: &str| leading_digits(&text(name)?).parse::<i64>().ok();
    if text("Country (Owner)")? != OWNER {
        return None;
    }
    Some(GermanState {
        id: text("ID")?,
        name: text("Name")?,
        category: text("State category")?,
        infrastructure: count("Infrastructure")?,
        slots: count("Building slot")?,
        military: count("Military factory")?,
        dockyards: count("Naval dockyard")?,
        civilian: count("Civilian factory")?,
        position: 0,
    })
}

fn cells(tree: &HtmlTree, tr: NodeId) -> Vec<NodeId> {
    tree.elements(tr)
        .into_iter()
        .filter(|cell| matches!(tree.tag(*cell), "td" | "th"))
        .collect()
}

/// A heading's words, or the title of the link its picture sits in.
fn heading(tree: &HtmlTree, cell: NodeId) -> String {
    let words = clean(&tree.text(cell));
    if !words.is_empty() {
        return words;
    }
    tree.find(cell, "a")
        .into_iter()
        .find_map(|link| tree.attr(link, "title"))
        .unwrap_or_default()
        .to_string()
}
