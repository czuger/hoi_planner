use crate::wiki::html_tree::{HtmlTree, NodeId, ROOT};
use crate::wiki::text::{clean, decode_entities, phrase};

/// Where the country page lists what it starts the game with.
const RESEARCH_ANCHOR: &str = "id=\"Research\"";
/// The research table's headings say this; the doctrine table's do not.
const TECHNOLOGY_HEADING: &str = "technology";
/// The note above a list meant for a DLC turned off.
const DLC_OFF: &str = "without";

/// The technologies the country starts one of the game's start dates with, as the country
/// page names them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartingResearch {
    /// The start year, which is the tab's title.
    pub year: i64,
    /// The names listed, in page order.
    pub names: Vec<String>,
}

/// The *Research* section of the country page: one tab per start date, each a table of the
/// technologies the country has then, with every DLC taken to be on (a list introduced by
/// « without » a DLC is skipped). Empty when the page has no such section.
pub fn parse_starting_research(markup: &str) -> Vec<StartingResearch> {
    let Some(section) = research_section(markup) else {
        return Vec::new();
    };
    let tree = HtmlTree::parse(section);
    tree.find(ROOT, "article")
        .into_iter()
        .filter_map(|tab| {
            let year = tree.attr(tab, "data-title")?.trim().parse().ok()?;
            let table = technology_table(&tree, tab)?;
            let names = tree
                .find(table, "td")
                .into_iter()
                .flat_map(|cell| cell_names(&tree, cell))
                .collect();
            Some(StartingResearch { year, names })
        })
        .collect()
}

/// From the section's heading to the next one.
fn research_section(markup: &str) -> Option<&str> {
    let rest = &markup[markup.find(RESEARCH_ANCHOR)?..];
    let end = ["<h2", "<h3"]
        .iter()
        .filter_map(|heading| rest.find(heading))
        .min()
        .unwrap_or(rest.len());
    Some(&rest[..end])
}

fn technology_table(tree: &HtmlTree, tab: NodeId) -> Option<NodeId> {
    tree.find(tab, "table").into_iter().find(|table| {
        tree.find(*table, "th")
            .first()
            .is_some_and(|th| phrase(&tree.text(*th)).contains(TECHNOLOGY_HEADING))
    })
}

/// The names a cell lists, but those under a « without » a DLC note.
fn cell_names(tree: &HtmlTree, cell: NodeId) -> Vec<String> {
    let mut names = Vec::new();
    let mut skip = false;
    for element in tree.elements(cell) {
        match tree.tag(element) {
            "p" => skip = phrase(&tree.text(element)).contains(DLC_OFF),
            "hr" => skip = false,
            "ul" if !skip => names.extend(
                tree.elements_named(element, "li")
                    .into_iter()
                    .map(|li| decode_entities(&clean(&tree.text(li))))
                    .filter(|name| !name.is_empty()),
            ),
            _ => {}
        }
    }
    names
}
