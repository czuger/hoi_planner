use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use crate::domain::Focus;
use crate::domain::rules::WIKI_BASE;
use crate::wiki::html_tree::{HtmlTree, NodeId, ROOT};
use crate::wiki::mutual_exclusion::make_exclusions_mutual;
use crate::wiki::requirement_list::{ListItem, parse_list_items};
use crate::wiki::text::{clean, decode_entities, phrase};

// safe: the patterns below are compile-time constants.
static ROW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^<tr id="([^"]+)">"#).expect("valid regex"));
static ICON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"<a href="(/File:[^"]+)" class="image" title="([^"]*?) icon"><img[^>]*?src="([^"]+)""#,
    )
    .expect("valid regex")
});
static NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"font-weight: bold; font-size:larger;">(.*?)<span id="#).expect("valid regex")
});
static DESCRIPTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"font-style: italic; font-size:smaller;">(.*?)</div>"#).expect("valid regex")
});
static HEADLINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"<h[23][^>]*>\s*<span class="mw-headline" id="([^"]+)""#).expect("valid regex")
});
static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").expect("valid regex"));

/// A row is the focus itself, what it requires, and what it does; nothing else on the page
/// phrases the requirements this way.
const PREREQUISITE_CELL: usize = 2;
const EFFECTS_CELL: usize = 3;
/// The country every effect is scoped to, which the cell opens with.
const SCOPE: &str = "Germany:";

const REQUIRES_ANY: &str = "requires one of the following";
const REQUIRES_ALL: &str = "requires the following";
const EXCLUDES: &str = "mutually exclusive with";

/// The focuses of the saved wiki page, in the order the page lists them.
///
/// Only the full-size `/images/...` icons count: a focus also appears inside the
/// prerequisite lists of the focuses that follow it, where the wiki links a `/thumb.php`
/// resized copy, and skipping those keeps the catalog unique.
pub fn parse_wiki_page(markup: &str) -> Vec<Focus> {
    let lines: Vec<&str> = markup.split('\n').collect();
    let row_ends = row_ends(&lines);
    let mut focuses = Vec::new();
    let mut seen = HashSet::new();
    let mut section = "Uncategorized".to_string();

    for (index, line) in lines.iter().enumerate() {
        if let Some(headline) = HEADLINE.captures(line) {
            section = headline[1].replace('_', " ");
        }
        let Some(row) = ROW.captures(line) else {
            continue;
        };
        let end = row_ends.get(&index).copied().unwrap_or(lines.len());
        let Some(focus) = read_row(&lines[index..end], &row[1], &section, focuses.len() as i64)
        else {
            continue;
        };
        if seen.insert((focus.id.clone(), focus.name.clone())) {
            focuses.push(focus);
        }
    }
    resolve(focuses)
}

/// Where each row's markup ends: the next row's first line, or the page's.
fn row_ends(lines: &[&str]) -> HashMap<usize, usize> {
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| ROW.is_match(line))
        .map(|(index, _)| index)
        .collect();
    starts
        .iter()
        .copied()
        .zip(starts.iter().skip(1).copied().chain([lines.len()]))
        .collect()
}

fn read_row(lines: &[&str], id: &str, section: &str, position: i64) -> Option<Focus> {
    // The icon and the name sit on the line after the row's, or on the row's own when its
    // first cell is one line long.
    let head = lines[..lines.len().min(3)].join("\n");
    let icon = ICON.captures(&head)?;
    if icon[3].starts_with("/thumb.php") {
        return None;
    }
    let raw_name = NAME
        .captures(&head)
        .map_or_else(|| icon[2].to_string(), |found| found[1].to_string());
    let name = plain_text(&raw_name);
    let description = DESCRIPTION
        .captures(&head)
        .map(|found| plain_text(&found[1]))
        .unwrap_or_default();
    let block = lines.join("\n");
    let (requires, excludes) = dependencies(&block);
    Some(Focus {
        id: id.to_string(),
        name,
        icon: format!("{WIKI_BASE}{}", &icon[3]),
        icon_page: format!("{WIKI_BASE}{}", &icon[1]),
        section: section.to_string(),
        position,
        requires,
        excludes,
        description,
        effects: effects(&block),
    })
}

/// Markup as the words it shows, single-spaced.
fn plain_text(markup: &str) -> String {
    clean(&TAGS.replace_all(&decode_entities(markup), ""))
}

/// The row's effects cell as lines, each indented by its depth in the nested lists; a box
/// (a national spirit) is a level below the line that brings it.
fn effects(block: &str) -> Vec<String> {
    let Some(cell) = block.split("\n<td>").nth(EFFECTS_CELL) else {
        return Vec::new();
    };
    let tree = HtmlTree::parse(cell);
    let mut lines = Vec::new();
    let loose = tree.inline_text(ROOT);
    if !loose.is_empty() && loose != SCOPE {
        lines.push(loose);
    }
    effect_lines(&tree, ROOT, 0, &mut lines);
    lines
}

/// The lines of the blocks inside an element, in order.
fn effect_lines(tree: &HtmlTree, id: NodeId, depth: usize, lines: &mut Vec<String>) {
    for element in tree.elements(id) {
        match tree.tag(element) {
            "ul" | "ol" => {
                for item in tree.elements_named(element, "li") {
                    let next = push_line(tree, item, depth, lines);
                    effect_lines(tree, item, next, lines);
                }
            }
            "div" | "p" if is_flavour(tree, element) => {}
            "div" | "p" => {
                let inner = if is_box(tree, element) {
                    depth + 1
                } else {
                    depth
                };
                let next = push_line(tree, element, inner, lines);
                effect_lines(tree, element, next.min(inner), lines);
            }
            _ => {}
        }
    }
}

/// Writes an element's own words at `depth`; returns the depth of what it holds.
fn push_line(tree: &HtmlTree, id: NodeId, depth: usize, lines: &mut Vec<String>) -> usize {
    let words = tree.inline_text(id);
    if words.is_empty() {
        return depth;
    }
    lines.push(format!("{}{words}", "  ".repeat(depth)));
    depth + 1
}

/// A box's italic text, the flavour of a national spirit or a modifier rather than an effect.
fn is_flavour(tree: &HtmlTree, id: NodeId) -> bool {
    tree.attr(id, "style")
        .is_some_and(|style| style.contains("font-style: italic"))
}

fn is_box(tree: &HtmlTree, id: NodeId) -> bool {
    tree.attr(id, "class")
        .is_some_and(|class| class.split(' ').any(|name| name == "eu4box"))
}

/// What one row says the focus needs, and what it rules out.
///
/// Anchors that are not focuses come back too; `resolve` drops them once it knows the whole
/// catalog.
fn dependencies(block: &str) -> (Vec<Vec<String>>, Vec<String>) {
    let mut requires = Vec::new();
    let mut excludes = Vec::new();
    let Some(cell) = block.split("\n<td>").nth(PREREQUISITE_CELL) else {
        return (requires, excludes);
    };
    for item in parse_list_items(cell) {
        let words = phrase(&item.text);
        if words.starts_with(REQUIRES_ANY) || words.starts_with(REQUIRES_ALL) {
            requires.extend(groups(&item));
        } else if words.starts_with(EXCLUDES) {
            excludes.extend(linked_focuses(&item));
        }
    }
    (requires, excludes)
}

fn linked_focuses(item: &ListItem) -> Vec<String> {
    item.children
        .iter()
        .flat_map(|child| child.focuses.iter().cloned())
        .collect()
}

/// One requirement list as groups, each needing one of its focuses taken.
///
/// "Requires the following" is one group per entry, "requires one of the following" a single
/// group of them all, and a list nesting the other kind is simply another group.
fn groups(item: &ListItem) -> Vec<Vec<String>> {
    if phrase(&item.text).starts_with(REQUIRES_ANY) {
        let choice = linked_focuses(item);
        return if choice.is_empty() {
            Vec::new()
        } else {
            vec![choice]
        };
    }
    let mut found = Vec::new();
    for child in &item.children {
        if phrase(&child.text).starts_with("requires") {
            found.extend(groups(child));
        } else if !child.focuses.is_empty() {
            found.push(child.focuses.clone());
        }
    }
    found
}

/// Keeps only the dependencies the catalog can name, and makes exclusion mutual.
///
/// A list can point at an ideology, a country or a branch this page does not carry. None can
/// be planned here, so they are dropped rather than left to block a focus forever: an emptied
/// group is no requirement at all. The wiki does not always write both sides of an exclusion.
fn resolve(mut focuses: Vec<Focus>) -> Vec<Focus> {
    let known: HashSet<String> = focuses.iter().map(|focus| focus.id.clone()).collect();
    for focus in &mut focuses {
        for group in &mut focus.requires {
            group.retain(|id| known.contains(id));
        }
        focus.requires.retain(|group| !group.is_empty());
        let own_id = focus.id.clone();
        focus
            .excludes
            .retain(|id| known.contains(id) && *id != own_id);
    }
    make_exclusions_mutual(&mut focuses, |focus| &focus.id, |focus| &mut focus.excludes);
    focuses
}
