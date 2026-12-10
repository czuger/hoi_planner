use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use crate::domain::{Catalog, EventKind, GameEvent};
use crate::wiki::condition::Condition;
use crate::wiki::focus_link::focus_links;
use crate::wiki::html_tree::{HtmlTree, NodeId, ROOT};
use crate::wiki::politics_entry::picture_links;
use crate::wiki::text::{clean, phrase};

// safe: the pattern is a compile-time constant.
static COST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"This decision costs (\d+) Political Power").expect("valid regex")
});

/// The subheading listing what fires an event.
const TRIGGERED_BY: &str = "is triggered only by";
/// The subheadings of a decision whose items may name focuses.
const DECISION_LISTS: [&str; 3] = [
    "visibility requirements:",
    "prerequisites:",
    "activation requirements:",
];
/// How a decision names a focus it needs, as text rather than a link.
const COMPLETED_FOCUS: [&str; 2] = ["has completed the focus", "has completed focus"];

/// One saved page of events or decisions.
#[derive(Debug, Clone, Copy)]
pub struct EventPageSource<'a> {
    /// Events or decisions.
    pub kind: EventKind,
    /// What the catalog lists the page's events under; a decision page lists its decisions
    /// under the page's own categories instead.
    pub label: &'a str,
    /// The page.
    pub markup: &'a str,
}

/// What fires an event, or what a decision needs, before events are resolved into focuses.
#[derive(Debug, Clone, Default)]
struct Needs {
    /// Groups of focus ids, every one needed.
    groups: Vec<Vec<String>>,
    /// The ways an event is fired, any of which will do; empty when the page names none.
    triggers: Vec<Trigger>,
}

/// One way an event is fired.
#[derive(Debug, Clone)]
enum Trigger {
    /// A focus.
    Focus(String),
    /// Another event, by the anchor its link points to.
    Event(String),
    /// Anything else, which a plan cannot decide.
    Other,
}

/// Reads the events and decisions of the German pages.
///
/// Each one is a box with an `<h3>` title and, when the page gives it, the game's id. What an
/// event needs is what fires it: a focus, or an event that a focus fires in turn. What a
/// decision needs is the focuses its lists name. Focuses are resolved against `focuses`, and a
/// group naming one the catalog does not carry is dropped whole, as that focus might be the one
/// meeting it.
pub fn parse_event_pages(pages: &[EventPageSource<'_>], focuses: &Catalog) -> Vec<GameEvent> {
    let mut events: Vec<GameEvent> = Vec::new();
    let mut needs: Vec<Needs> = Vec::new();
    let mut anchors: HashMap<String, String> = HashMap::new();
    for page in pages {
        let tree = HtmlTree::parse(page.markup);
        for (mut event, anchor, need) in read_page(&tree, page, focuses) {
            event.id = unique_id(&event.id, &events);
            event.position = events.len() as i64;
            anchors.insert(anchor, event.id.clone());
            anchors.insert(event.id.clone(), event.id.clone());
            events.push(event);
            needs.push(need);
        }
    }
    let resolver = Resolver {
        needs: events
            .iter()
            .map(|event| event.id.clone())
            .zip(needs)
            .collect(),
        anchors,
    };
    for event in &mut events {
        let groups = resolver.groups(&event.id, &mut HashSet::new());
        event.requires = known_groups(groups.unwrap_or_default(), focuses);
    }
    events
}

/// An id no earlier entry has, numbered when the page repeats one.
fn unique_id(id: &str, events: &[GameEvent]) -> String {
    let taken = |candidate: &str| events.iter().any(|event| event.id == candidate);
    if !taken(id) {
        return id.to_string();
    }
    (2..)
        .map(|count| format!("{id}__{count}"))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| id.to_string())
}

/// The entries of one page, each with the anchor of its title and what it needs.
fn read_page(
    tree: &HtmlTree,
    page: &EventPageSource<'_>,
    focuses: &Catalog,
) -> Vec<(GameEvent, String, Needs)> {
    let mut section = page.label.to_string();
    let mut entries = Vec::new();
    for node in tree.descendants(ROOT) {
        let level = tree.tag(node);
        if !matches!(level, "h2" | "h3") {
            continue;
        }
        let Some(headline) = headline(tree, node) else {
            continue;
        };
        if level == "h2" {
            if page.kind == EventKind::Decision {
                section = clean(&tree.text(headline));
            }
            continue;
        }
        let Some(event_box) = event_box(tree, node) else {
            continue;
        };
        let anchor = tree.attr(headline, "id").unwrap_or("").to_string();
        let event = GameEvent {
            id: game_id(tree, event_box).unwrap_or_else(|| anchor.clone()),
            name: clean(&tree.text(headline)),
            kind: page.kind,
            section: section.clone(),
            icon: picture_links(tree, Some(headline)).0.unwrap_or_default(),
            options: options(tree, event_box),
            cost: cost(tree, event_box),
            requires: Vec::new(),
            position: 0,
        };
        let needs = match page.kind {
            EventKind::Event => event_needs(tree, event_box),
            EventKind::Decision => decision_needs(tree, event_box, focuses),
        };
        entries.push((event, anchor, needs));
    }
    entries
}

/// The `mw-headline` span of a heading.
fn headline(tree: &HtmlTree, heading: NodeId) -> Option<NodeId> {
    tree.find(heading, "span")
        .into_iter()
        .find(|span| tree.attr(*span, "class") == Some("mw-headline"))
}

/// The box an entry's title opens.
fn event_box(tree: &HtmlTree, heading: NodeId) -> Option<NodeId> {
    let mut parent = tree.parent(heading);
    while let Some(id) = parent {
        if tree.tag(id) == "div" && has_class(tree, id, "eu4box") {
            return Some(id);
        }
        parent = tree.parent(id);
    }
    None
}

fn has_class(tree: &HtmlTree, node: NodeId, class: &str) -> bool {
    tree.attr(node, "class")
        .is_some_and(|classes| classes.split_whitespace().any(|name| name == class))
}

/// The game's id, which the box's heading gives as the title of an `<abbr>`.
fn game_id(tree: &HtmlTree, event_box: NodeId) -> Option<String> {
    tree.find(event_box, "abbr")
        .into_iter()
        .find_map(|abbr| tree.attr(abbr, "title"))
        .map(clean)
        .filter(|id| !id.is_empty())
}

/// The words of each of an event's options, in order.
fn options(tree: &HtmlTree, event_box: NodeId) -> Vec<String> {
    tree.find(event_box, "div")
        .into_iter()
        .filter(|div| has_class(tree, *div, "option_title"))
        .map(|div| clean(&tree.text(div)))
        .filter(|option| !option.is_empty())
        .collect()
}

/// What a decision costs in political power.
fn cost(tree: &HtmlTree, event_box: NodeId) -> Option<i64> {
    let text = clean(&tree.text(event_box));
    COST.captures(&text)?.get(1)?.as_str().parse().ok()
}

/// The items of the list following each subheading of the box that `wanted` accepts.
fn listed_items(tree: &HtmlTree, event_box: NodeId, wanted: impl Fn(&str) -> bool) -> Vec<NodeId> {
    tree.find(event_box, "span")
        .into_iter()
        .filter(|span| has_class(tree, *span, "subheading"))
        .filter(|span| wanted(&phrase(&tree.text(*span))))
        .filter_map(|span| {
            let parent = tree.parent(span)?;
            let siblings = tree.elements(parent);
            let at = siblings.iter().position(|node| *node == span)?;
            siblings[at + 1..]
                .iter()
                .copied()
                .find(|node| tree.tag(*node) == "ul")
        })
        .flat_map(|list| tree.elements_named(list, "li"))
        .collect()
}

/// What fires an event: each item of *Is triggered only by* is a focus, an event, or
/// something else.
fn event_needs(tree: &HtmlTree, event_box: NodeId) -> Needs {
    let triggers = listed_items(tree, event_box, |heading| heading == TRIGGERED_BY)
        .into_iter()
        .map(|item| trigger(tree, item))
        .collect();
    Needs {
        groups: Vec::new(),
        triggers,
    }
}

fn trigger(tree: &HtmlTree, item: NodeId) -> Trigger {
    if let Some(focus) = focus_links(tree, item, true).into_iter().next() {
        return Trigger::Focus(focus);
    }
    let event = tree
        .find(item, "a")
        .into_iter()
        .filter_map(|link| tree.attr(link, "href"))
        .filter(|href| href.contains("_events#") || href.starts_with('#'))
        .find_map(|href| href.split_once('#').map(|(_, anchor)| anchor.to_string()));
    match event {
        Some(anchor) if phrase(&tree.own_text(item)).contains("event") => Trigger::Event(anchor),
        _ => Trigger::Other,
    }
}

/// What a decision needs: the focuses its lists name, by link or by name.
fn decision_needs(tree: &HtmlTree, event_box: NodeId, focuses: &Catalog) -> Needs {
    let items = listed_items(tree, event_box, |heading| DECISION_LISTS.contains(&heading));
    let groups = items
        .into_iter()
        .filter_map(|item| {
            let condition = Condition::of_item(tree, item);
            condition
                .groups()
                .or_else(|| named_focuses(&tree.own_text(item), focuses).map(|group| vec![group]))
        })
        .flatten()
        .collect();
    Needs {
        groups,
        triggers: Vec::new(),
    }
}

/// `Has completed the focus A or B`, as one group, when every name is a focus of the catalog.
fn named_focuses(text: &str, focuses: &Catalog) -> Option<Vec<String>> {
    let lowered = phrase(text);
    let prefix = COMPLETED_FOCUS
        .iter()
        .find(|prefix| lowered.starts_with(**prefix))?;
    let names = clean(text)[prefix.len()..].to_string();
    names
        .split(" or ")
        .map(|name| {
            let name = name.trim().trim_matches(['"', '“', '”']);
            focuses
                .entries()
                .iter()
                .find(|focus| focus.name.eq_ignore_ascii_case(name))
                .map(|focus| focus.id.clone())
        })
        .collect()
}

/// The groups that name only focuses of the catalog.
fn known_groups(groups: Vec<Vec<String>>, focuses: &Catalog) -> Vec<Vec<String>> {
    let mut known: Vec<Vec<String>> = Vec::new();
    for group in groups {
        if group.iter().all(|id| focuses.contains(id)) && !known.contains(&group) {
            known.push(group);
        }
    }
    known
}

/// Turns what fires an event into focuses, following the events that fire it.
struct Resolver {
    needs: HashMap<String, Needs>,
    anchors: HashMap<String, String>,
}

impl Resolver {
    /// The groups an entry needs, or `None` when nothing a plan decides constrains it.
    /// `visiting` stops a loop of events firing each other.
    fn groups(&self, id: &str, visiting: &mut HashSet<String>) -> Option<Vec<Vec<String>>> {
        let needs = self.needs.get(id)?;
        if !visiting.insert(id.to_string()) {
            return None;
        }
        let mut groups = needs.groups.clone();
        if !needs.triggers.is_empty() {
            let any = needs
                .triggers
                .iter()
                .map(|trigger| self.condition(trigger, visiting))
                .collect();
            groups.extend(Condition::Or(any).groups().unwrap_or_default());
        }
        visiting.remove(id);
        (!groups.is_empty()).then_some(groups)
    }

    fn condition(&self, trigger: &Trigger, visiting: &mut HashSet<String>) -> Condition {
        match trigger {
            Trigger::Focus(id) => Condition::Focus(id.clone()),
            Trigger::Other => Condition::Other,
            Trigger::Event(anchor) => {
                let groups = self
                    .anchors
                    .get(anchor)
                    .and_then(|id| self.groups(id, visiting));
                match groups {
                    Some(groups) => Condition::And(
                        groups
                            .into_iter()
                            .map(|group| {
                                Condition::Or(group.into_iter().map(Condition::Focus).collect())
                            })
                            .collect(),
                    ),
                    None => Condition::Other,
                }
            }
        }
    }
}
