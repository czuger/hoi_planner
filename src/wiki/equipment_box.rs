use std::collections::HashMap;

use crate::wiki::html_tree::{HtmlTree, NodeId, ROOT};
use crate::wiki::politics_entry::picture_links;
use crate::wiki::text::{clean, phrase};

/// The class of the box a land or air item is drawn in.
const LAND_BOX: &str = "eu4box-inline";
/// The class of the collapsed table a ship's hull is drawn in.
const NAVAL_BOX: &str = "innercollapse";
/// Where a box's resources link to; modules cost none.
const RESOURCES_LINK: &str = "/Production#Resources";
const PRODUCTION_COST: &str = "Production cost";
/// What a hull states and a ship's module does not.
const CREW: &str = "service manpower";

/// An item as a technology's Effects cell shows it unlocked.
#[derive(Debug, Clone, PartialEq)]
pub struct EquipmentBox {
    /// The name as the box heads it.
    pub name: String,
    /// The wiki's copy of its picture.
    pub icon: Option<String>,
    /// The picture's page on the wiki.
    pub icon_page: Option<String>,
    /// What one unit costs.
    pub cost: f64,
    /// Whether it is a hull, built in dockyards.
    pub naval: bool,
}

/// The producible items of an Effects cell, in the order it shows them.
///
/// A box is kept when it takes resources and costs a plain number, which units and tactics do
/// not, and is not a module: on land and in the air a module adds to the stats of what it is
/// fitted to (`+6`, `-35%`), and at sea only a hull has a crew.
pub fn equipment_boxes(tree: &HtmlTree, cell: NodeId) -> Vec<EquipmentBox> {
    tree.descendants(cell)
        .into_iter()
        .filter_map(|node| match tree.tag(node) {
            "div" if has_class(tree, node, LAND_BOX) => land_box(tree, node),
            "table" if has_class(tree, node, NAVAL_BOX) => naval_box(tree, node),
            _ => None,
        })
        .collect()
}

/// The items a page lists outside its tables, by the anchor heading each box.
///
/// The artillery page draws its items in a section of their own, which its technologies link to
/// (`#Towed_Artillery_(Equipment)`) instead of showing the box.
pub fn listed_boxes(tree: &HtmlTree) -> HashMap<String, EquipmentBox> {
    tree.find(ROOT, "div")
        .into_iter()
        .filter(|div| has_class(tree, *div, LAND_BOX) && !in_table(tree, *div))
        .filter_map(|div| Some((box_anchor(tree, div)?, land_box(tree, div)?)))
        .collect()
}

/// The items an Effects cell links to among those the page lists, in the order it links them.
///
/// A link whose anchor leads nowhere is matched on its text: the page misspells two anchors
/// (`Advaced_Artillery_(Equipment)`), so their links are dead on the wiki itself.
pub fn linked_boxes(
    tree: &HtmlTree,
    cell: NodeId,
    listed: &HashMap<String, EquipmentBox>,
) -> Vec<EquipmentBox> {
    tree.find(cell, "a")
        .into_iter()
        .filter_map(|link| {
            let anchor = tree.attr(link, "href")?.strip_prefix('#')?;
            listed
                .get(anchor)
                .or_else(|| {
                    let text = clean(&tree.text(link));
                    listed.values().find(|found| found.name == text)
                })
                .cloned()
        })
        .collect()
}

fn land_box(tree: &HtmlTree, node: NodeId) -> Option<EquipmentBox> {
    let heading = heading_of(tree, node)?;
    let name = clean(&tree.text(heading));
    let text = clean(&tree.text(node));
    if changes_stats(&text) {
        return None;
    }
    priced(tree, node, name, &text, false)
}

fn naval_box(tree: &HtmlTree, node: NodeId) -> Option<EquipmentBox> {
    let name = image_link(tree, node)
        .and_then(|link| tree.attr(link, "title"))
        .map(clean)?;
    let text = clean(&tree.text(node));
    if !phrase(&text).contains(CREW) {
        return None;
    }
    priced(tree, node, name, &text, true)
}

fn priced(
    tree: &HtmlTree,
    node: NodeId,
    name: String,
    text: &str,
    naval: bool,
) -> Option<EquipmentBox> {
    let takes_resources = tree
        .find(node, "a")
        .into_iter()
        .any(|link| tree.attr(link, "href") == Some(RESOURCES_LINK));
    let cost = production_cost(text)?;
    if name.is_empty() || !takes_resources {
        return None;
    }
    let (icon, icon_page) = picture_links(tree, image_link(tree, node));
    Some(EquipmentBox {
        name,
        icon,
        icon_page,
        cost,
        naval,
    })
}

/// The picture of a box, as opposed to the icons of its resources and stats.
fn image_link(tree: &HtmlTree, node: NodeId) -> Option<NodeId> {
    tree.find(node, "a")
        .into_iter()
        .find(|link| has_class(tree, *link, "image"))
}

/// The first `Production cost` of a box's text, when it is a number rather than a share.
fn production_cost(text: &str) -> Option<f64> {
    let (_, after) = text.split_once(PRODUCTION_COST)?;
    let value = after.trim_start_matches([':', ' ']);
    let end = value
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(value.len());
    let (number, rest) = value.split_at(end);
    if rest.starts_with('%') {
        return None;
    }
    number.parse().ok()
}

fn heading_of(tree: &HtmlTree, node: NodeId) -> Option<NodeId> {
    tree.find(node, "div")
        .into_iter()
        .find(|div| has_class(tree, *div, "heading"))
}

fn box_anchor(tree: &HtmlTree, node: NodeId) -> Option<String> {
    let heading = heading_of(tree, node)?;
    tree.descendants(heading)
        .into_iter()
        .find_map(|element| tree.attr(element, "id"))
        .map(str::to_string)
}

fn in_table(tree: &HtmlTree, node: NodeId) -> bool {
    let mut current = tree.parent(node);
    while let Some(parent) = current {
        if tree.tag(parent) == "table" {
            return true;
        }
        current = tree.parent(parent);
    }
    false
}

/// Whether a box writes a signed value, which only a module does.
fn changes_stats(text: &str) -> bool {
    text.split(|c: char| c.is_whitespace() || c == ':')
        .any(|word| {
            let mut chars = word.chars();
            matches!(chars.next(), Some('+' | '-' | '−'))
                && chars.next().is_some_and(|c| c.is_ascii_digit())
        })
}

fn has_class(tree: &HtmlTree, node: NodeId, class: &str) -> bool {
    tree.attr(node, "class")
        .is_some_and(|classes| classes.split_whitespace().any(|name| name == class))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cost_is_the_number_after_the_label() {
        assert_eq!(
            production_cost("Reliability: 80% Production cost: 3.20 Armor"),
            Some(3.2)
        );
        assert_eq!(production_cost("Production cost : 400"), Some(400.0));
    }

    #[test]
    fn a_signed_value_marks_a_module() {
        assert!(changes_stats("Air Defense: +6 Production cost: 1"));
        assert!(changes_stats("Reliability: -35%"));
        assert!(changes_stats("Max Speed:-0.6 km/h"));
        assert!(!changes_stats(
            "Anti-Tank Armored Car Reliability: 80% Inter-War Chassis"
        ));
    }

    #[test]
    fn a_share_or_a_signed_cost_is_no_price() {
        assert_eq!(
            production_cost("Production cost : +10% Production cost : 2"),
            None
        );
        assert_eq!(production_cost("Production cost: -30%"), None);
        assert_eq!(production_cost("Reliability: 80%"), None);
    }
}
