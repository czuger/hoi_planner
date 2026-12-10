use std::collections::HashSet;

use crate::domain::Doctrine;
use crate::wiki::html_tree::{HtmlTree, NodeId, ROOT};
use crate::wiki::politics_entry::picture_links;
use crate::wiki::text::{clean, phrase};

/// The heading of the grand doctrines.
const GRAND_SECTION: &str = "Grand_Doctrines";
/// The heading of the subdoctrines, whose own headings are the tracks.
const SUB_SECTION: &str = "Subdoctrines";
/// What an effect line restricting a doctrine to an ideology opens with.
const RESTRICTION: &str = "available only with:";
/// The country whose starting doctrines are flagged.
const COUNTRY: &str = "German Reich";

/// One saved doctrine page, with the folder it covers.
#[derive(Debug, Clone, Copy)]
pub struct DoctrinePageSource<'a> {
    /// The folder as the catalog names it on screen: `Terre`, `Mer`, `Air`.
    pub folder: &'a str,
    /// The page.
    pub markup: &'a str,
}

/// Reads the grand doctrines and subdoctrines of the land, naval and air doctrine pages.
///
/// A doctrine is an `<h4>` in a table cell, under the *Grand Doctrines* heading or, for a
/// subdoctrine, under its track's heading in *Subdoctrines*. The DLC notices are not kept, as
/// every DLC is taken to be on.
pub fn parse_doctrine_pages(pages: &[DoctrinePageSource<'_>]) -> Vec<Doctrine> {
    let mut doctrines: Vec<Doctrine> = Vec::new();
    let mut used: HashSet<String> = HashSet::new();
    for page in pages {
        let tree = HtmlTree::parse(page.markup);
        let starting = starting_doctrines(&tree);
        for mut doctrine in read_page(&tree, page.folder) {
            if used.contains(&doctrine.id) {
                doctrine.id = format!("{}__{}", page.folder, doctrine.id);
            }
            used.insert(doctrine.id.clone());
            doctrine.starting = starting.contains(&doctrine.name);
            doctrine.position = doctrines.len() as i64;
            doctrines.push(doctrine);
        }
    }
    doctrines
}

/// The doctrines of one page, in document order, positions left to the caller.
fn read_page(tree: &HtmlTree, folder: &str) -> Vec<Doctrine> {
    let mut section = String::new();
    let mut track: Option<String> = None;
    let mut doctrines = Vec::new();
    for node in tree.descendants(ROOT) {
        let level = tree.tag(node);
        if !matches!(level, "h2" | "h3" | "h4") {
            continue;
        }
        let Some(headline) = headline(tree, node) else {
            continue;
        };
        let anchor = tree.attr(headline, "id").unwrap_or("").to_string();
        let name = clean(&tree.text(headline));
        match level {
            "h2" => {
                section = anchor;
                track = None;
            }
            "h3" if section == SUB_SECTION => track = Some(name),
            "h4" if section == GRAND_SECTION || (section == SUB_SECTION && track.is_some()) => {
                if let Some(cell) = ancestor(tree, node, "td") {
                    doctrines.push(doctrine(tree, cell, anchor, name, folder, track.clone()));
                }
            }
            _ => {}
        }
    }
    doctrines
}

/// A doctrine read off its table cell.
fn doctrine(
    tree: &HtmlTree,
    cell: NodeId,
    id: String,
    name: String,
    folder: &str,
    track: Option<String>,
) -> Doctrine {
    let (icon, icon_page) = icon_links(tree, cell);
    let (restricted_to, effects) = effects(tree, cell);
    let milestones = if track.is_some() {
        milestones(tree, cell)
    } else {
        Vec::new()
    };
    Doctrine {
        id,
        name,
        icon: icon.unwrap_or_default(),
        icon_page: icon_page.unwrap_or_default(),
        folder: folder.to_string(),
        track,
        effects,
        milestones,
        restricted_to,
        starting: false,
        position: 0,
    }
}

/// The `mw-headline` span of a heading.
fn headline(tree: &HtmlTree, heading: NodeId) -> Option<NodeId> {
    tree.find(heading, "span")
        .into_iter()
        .find(|span| tree.attr(*span, "class") == Some("mw-headline"))
}

/// The nearest enclosing element of one tag.
fn ancestor(tree: &HtmlTree, node: NodeId, tag: &str) -> Option<NodeId> {
    let mut parent = tree.parent(node);
    while let Some(id) = parent {
        if tree.tag(id) == tag {
            return Some(id);
        }
        parent = tree.parent(id);
    }
    None
}

/// The doctrine's own icon: the cell's first link to a file page, as a DLC notice before it
/// carries a picture of its own.
fn icon_links(tree: &HtmlTree, cell: NodeId) -> (Option<String>, Option<String>) {
    let link = tree.find(cell, "a").into_iter().find(|link| {
        tree.attr(*link, "href")
            .is_some_and(|href| href.starts_with("/File:"))
    });
    picture_links(tree, link)
}

/// The cell's effect lines, and the ideology the first of them may restrict it to.
fn effects(tree: &HtmlTree, cell: NodeId) -> (Option<String>, Vec<String>) {
    let Some(list) = tree.find(cell, "div").into_iter().find_map(|div| {
        let is_list = tree.attr(div, "class") == Some("plainlist");
        is_list.then(|| tree.elements_named(div, "ul").first().copied())?
    }) else {
        return (None, Vec::new());
    };
    let mut restricted_to = None;
    let mut effects = Vec::new();
    for item in tree.elements_named(list, "li") {
        let line = clean(&tree.text(item));
        if phrase(&line).starts_with(RESTRICTION) {
            restricted_to = Some(clean(&line[RESTRICTION.len()..]));
        } else if !line.is_empty() {
            effects.push(line);
        }
    }
    (restricted_to, effects)
}

/// A subdoctrine's milestones: the headings of the row above its own, the first excepted
/// (`Subdoctrine`), each without the mastery it takes.
fn milestones(tree: &HtmlTree, cell: NodeId) -> Vec<String> {
    let Some(row) = ancestor(tree, cell, "tr") else {
        return Vec::new();
    };
    let Some(body) = tree.parent(row) else {
        return Vec::new();
    };
    let rows = tree.elements_named(body, "tr");
    let heading = rows
        .iter()
        .take_while(|other| **other != row)
        .filter(|other| !tree.elements_named(**other, "th").is_empty())
        .last();
    let Some(heading) = heading else {
        return Vec::new();
    };
    tree.elements_named(*heading, "th")
        .into_iter()
        .skip(1)
        .map(|th| {
            let text = clean(&tree.text(th));
            clean(text.trim_start_matches(|c: char| c.is_ascii_digit()))
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// The names of the doctrines the country starts the 1936 game with, from the *Starting
/// Doctrines* table: its `Countries` column, and not `Countries (1939 Only)`, which is why the
/// headings are matched whole here rather than through `table_rows`.
fn starting_doctrines(tree: &HtmlTree) -> HashSet<String> {
    let mut names = HashSet::new();
    for table in tree.find(ROOT, "table") {
        let rows = tree.find(table, "tr");
        let Some((head, body)) = rows.split_first() else {
            continue;
        };
        let headings: Vec<String> = cells(tree, *head)
            .into_iter()
            .map(|cell| clean(&tree.text(cell)))
            .collect();
        let column = |names: &[&str]| {
            headings
                .iter()
                .position(|heading| names.contains(&heading.as_str()))
        };
        let doctrine = column(&["Doctrine", "Starting Doctrine"]);
        let (Some(doctrine), Some(countries)) = (doctrine, column(&["Countries"])) else {
            continue;
        };
        for row in body {
            let cells = cells(tree, *row);
            let (Some(name), Some(holders)) = (cells.get(doctrine), cells.get(countries)) else {
                continue;
            };
            if clean(&tree.text(*holders)).contains(COUNTRY) {
                names.insert(clean(&tree.text(*name)));
            }
        }
    }
    names
}

fn cells(tree: &HtmlTree, row: NodeId) -> Vec<NodeId> {
    tree.elements(row)
        .into_iter()
        .filter(|cell| matches!(tree.tag(*cell), "td" | "th"))
        .collect()
}
