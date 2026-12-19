use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use crate::domain::{Hull, HullRule, ShipDesigner, ShipModule, TechnologyCatalog};
use crate::wiki::designer_table::{
    Research, anchor, cell_text, column, cost, row_id, rows, special_project,
};
use crate::wiki::html_table::{TableRow, section_tree};
use crate::wiki::html_tree::{HtmlTree, NodeId};
use crate::wiki::politics_entry::picture_links;
use crate::wiki::text::clean;

// safe: the patterns are compile-time constants.
static SLOT_COUNTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)\s*/\s*(\d+)").expect("valid regex"));
static WITHOUT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(without any ([^)]*)\)").expect("valid regex"));

/// The tables of hulls, each a class: the heading it opens with and the one after it. The
/// convoy is not designed.
const HULL_SECTIONS: [(&str, &str); 5] = [
    ("Destroyer", "Cruiser"),
    ("Cruiser", "Battleship"),
    ("Battleship", "Carrier"),
    ("Carrier", "Submarine"),
    ("Submarine", "Convoy"),
];

/// The hulls whose technology is not named after them; every other hull needs the technology
/// of its own id. The table has no Prerequisites column.
const HULL_TECHNOLOGIES: [(&str, &str); 5] = [
    ("Panzerschiff", "panzerschiffe"),
    ("Coastal_Defense_Ship", "Coastal_Defense_Ships"),
    ("Pre-Dreadnought", "Pre-Dreadnought_Ships"),
    ("Converted_Cruiser", "Deck_Conversions"),
    ("Converted_Battleship", "Deck_Conversions"),
];

/// The tables of modules, in page order; each runs to the next heading.
const MODULE_SECTIONS: [&str; 25] = [
    "Engine",
    "Armor",
    "Deck_Armor",
    "Runway_Reinforcements",
    "Rapid_Fire_Guns",
    "Medium_Battery",
    "Heavy_Battery",
    "Secondary_Batteries",
    "Anti-Air",
    "Torpedo_Launchers",
    "Torpedo_Room",
    "Radar",
    "Sonar",
    "Snorkels",
    "Fire_Control_Systems",
    "Anti-Submarine_Warfare",
    "Mine_Warfare",
    "Aircraft_Facilities",
    "Hangar_Space",
    "Coating",
    "Deck_Guns",
    "Fuel",
    "Missile_Launcher",
    "Nuclear_Missile_Launcher",
    "References",
];

/// The tables of which a design carries one module at most.
const ONCE: [&str; 13] = [
    "Engine",
    "Armor",
    "Deck_Armor",
    "Runway_Reinforcements",
    "Radar",
    "Sonar",
    "Snorkels",
    "Fire_Control_Systems",
    "Aircraft_Facilities",
    "Coating",
    "Fuel",
    "Missile_Launcher",
    "Nuclear_Missile_Launcher",
];

/// The ship designer of the saved page, its prerequisites resolved against the research tree.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipDesignerPage {
    /// The hulls and modules.
    pub designer: ShipDesigner,
    /// The prerequisites no technology answers to, which were dropped.
    pub unknown: Vec<String>,
}

/// A hull as its row gives it, before its technology is looked up.
struct ReadHull {
    hull: Hull,
    /// Every anchor of its name cell, which the *Eligible Hulls* links point at.
    anchors: Vec<String>,
}

/// The hulls of the page, by any of their anchors and by name, which the *Eligible Hulls*
/// links are resolved against.
struct HullNames {
    by_anchor: HashMap<String, String>,
    by_name: HashMap<String, String>,
}

impl HullNames {
    fn new(hulls: &[ReadHull]) -> HullNames {
        let mut by_anchor = HashMap::new();
        let mut by_name = HashMap::new();
        for read in hulls {
            by_name.insert(read.hull.name.clone(), read.hull.id.clone());
            by_anchor.insert(read.hull.id.clone(), read.hull.id.clone());
            for alias in &read.anchors {
                by_anchor.insert(alias.clone(), read.hull.id.clone());
            }
        }
        HullNames { by_anchor, by_name }
    }

    /// The hull a link names, by its anchor or else its words (the page misspells some
    /// anchors), its words underscored when no hull answers.
    fn hull(&self, target: &str, words: &str) -> String {
        self.by_anchor
            .get(target)
            .or_else(|| self.by_name.get(words))
            .cloned()
            .unwrap_or_else(|| words.replace(' ', "_"))
    }
}

/// Reads the ship designer page: the hulls of each class, with their fixed and custom slots,
/// and the modules of each table, with the hulls they fit. A hull or a module whose
/// prerequisites name no technology is left out.
pub fn parse_ship_designer(markup: &str, technologies: &TechnologyCatalog) -> ShipDesignerPage {
    let mut research = Research::new(technologies);
    let read = read_hulls(markup);
    let names = HullNames::new(&read);
    let mut modules = Vec::new();
    for pair in MODULE_SECTIONS.windows(2) {
        read_modules(
            markup,
            pair[0],
            pair[1],
            &names,
            &mut modules,
            &mut research,
        );
    }
    let hulls = read
        .into_iter()
        .filter_map(|read| {
            let mut hull = read.hull;
            let technology = HULL_TECHNOLOGIES
                .iter()
                .find(|(id, _)| *id == hull.id)
                .map_or(hull.id.as_str(), |(_, technology)| technology);
            hull.requires = vec![vec![research.technology(technology)?]];
            Some(hull)
        })
        .collect();
    ShipDesignerPage {
        designer: ShipDesigner::new(hulls, modules),
        unknown: research.unknown,
    }
}

fn read_hulls(markup: &str) -> Vec<ReadHull> {
    let mut hulls = Vec::new();
    for (start, end) in HULL_SECTIONS {
        let tree = section_tree(markup, &anchor(start), &anchor(end));
        for row in rows(&tree) {
            if let Some(hull) = read_hull(&tree, &row, start, hulls.len()) {
                hulls.push(hull);
            }
        }
    }
    hulls
}

fn read_hull(tree: &HtmlTree, row: &TableRow, class: &str, position: usize) -> Option<ReadHull> {
    let name_cell = column(row, "Hull")?;
    // The heading breaks its line before « (fixed / custom) ».
    let counts = row
        .iter()
        .find(|(heading, _)| heading.starts_with("Modules"))
        .map(|(_, cell)| cell_text(tree, *cell))?;
    let counts = SLOT_COUNTS.captures(&counts)?;
    let picture = column(row, "");
    let name = full_name(tree, picture)
        .unwrap_or_else(|| format!("{} {class}", cell_text(tree, name_cell)));
    let (icon, icon_page) = picture_links(tree, picture);
    let anchors = tree
        .find(name_cell, "span")
        .into_iter()
        .filter_map(|span| tree.attr(span, "id"))
        .map(str::to_string)
        .collect();
    Some(ReadHull {
        hull: Hull {
            id: name.replace(' ', "_"),
            name,
            icon: icon.unwrap_or_default(),
            icon_page: icon_page.unwrap_or_default(),
            class: class.to_string(),
            cost: column(row, "Production Cost").map_or(0.0, |c| cost(tree, c).0),
            fixed_slots: counts[1].parse().unwrap_or(0),
            custom_slots: counts[2].parse().unwrap_or(0),
            requires: Vec::new(),
            position: position as i64,
        },
        anchors,
    })
}

/// The hull's full name, which its row gives only in its picture's words: the name cell says
/// `1936` under *Destroyer*.
fn full_name(tree: &HtmlTree, picture: Option<NodeId>) -> Option<String> {
    let image = tree.find(picture?, "img").first().copied()?;
    tree.attr(image, "alt")
        .map(clean)
        .filter(|alt| !alt.is_empty())
}

fn read_modules(
    markup: &str,
    start: &str,
    end: &str,
    names: &HullNames,
    modules: &mut Vec<ShipModule>,
    research: &mut Research,
) {
    let tree = section_tree(markup, &anchor(start), &anchor(end));
    let mut seen: HashSet<String> = modules.iter().map(|m| m.id.clone()).collect();
    for row in rows(&tree) {
        let Some(name_cell) = column(&row, "Module") else {
            continue;
        };
        let prerequisites = column(&row, "Prerequisites");
        let special_project = special_project(&tree, prerequisites);
        let requires = if special_project.is_empty() {
            let Some(requires) = research.requires(&tree, prerequisites) else {
                continue;
            };
            requires
        } else {
            Vec::new()
        };
        let name = cell_text(&tree, name_cell);
        let mut id = row_id(&tree, name_cell, &name);
        if !seen.insert(id.clone()) {
            id = format!("{id}__{start}");
            seen.insert(id.clone());
        }
        let (icon, icon_page) = picture_links(&tree, column(&row, ""));
        let (flat, percent) =
            column(&row, "Production Cost").map_or((0.0, 0.0), |c| cost(&tree, c));
        modules.push(ShipModule {
            id,
            name,
            alt_name: column(&row, "Alternative Name")
                .map(|c| cell_text(&tree, c))
                .unwrap_or_default(),
            icon: icon.unwrap_or_default(),
            icon_page: icon_page.unwrap_or_default(),
            family: start.to_string(),
            hulls: hull_rules(&tree, column(&row, "Eligible Hulls"), names),
            unique: if ONCE.contains(&start) {
                start.replace('_', " ")
            } else {
                String::new()
            },
            cost: flat,
            cost_percent: percent,
            requires,
            special_project,
            position: modules.len() as i64,
        });
    }
}

/// The hulls an *Eligible Hulls* cell lets a module go on, one rule per hull or class an item
/// names.
fn hull_rules(tree: &HtmlTree, cell: Option<NodeId>, names: &HullNames) -> Vec<HullRule> {
    let Some(cell) = cell else {
        return Vec::new();
    };
    tree.find(cell, "li")
        .into_iter()
        .flat_map(|item| item_rules(tree, item, names))
        .collect()
}

/// One item: its links before « except » are what it names, those after what it leaves out,
/// and « (without any A or B) » what a design holding it must not hold, links or not.
fn item_rules(tree: &HtmlTree, item: NodeId, names: &HullNames) -> Vec<HullRule> {
    let said = clean(&tree.text(item));
    let except_at = said.find(" except ").unwrap_or(said.len());
    let found = WITHOUT.captures(&said);
    let aside = found
        .as_ref()
        .and_then(|found| found.get(0))
        .map_or(0..0, |whole| whole.range());
    let without: Vec<String> = found
        .map(|found| {
            found[1]
                .split(" or ")
                .map(|name| name.trim().to_string())
                .collect()
        })
        .unwrap_or_default();
    let mut named = Vec::new();
    let mut except = Vec::new();
    let mut from = 0;
    for link in tree.find(item, "a") {
        let Some(target) = tree.attr(link, "href").and_then(hull_anchor) else {
            continue;
        };
        let words = clean(&tree.text(link));
        let at = said[from..].find(&words).map_or(from, |at| from + at);
        from = at + words.len();
        if aside.contains(&at) {
            continue;
        }
        if at > except_at {
            except.push(names.hull(target, &words));
        } else {
            named.push((target.to_string(), words));
        }
    }
    named
        .into_iter()
        .map(|(target, words)| {
            let class = HULL_SECTIONS.iter().any(|(class, _)| *class == target);
            HullRule {
                class: if class { target.clone() } else { String::new() },
                hull: if class {
                    String::new()
                } else {
                    names.hull(&target, &words)
                },
                except: except.clone(),
                without: without.clone(),
            }
        })
        .collect()
}

/// The anchor of a link within this page, written bare (`#Destroyer`) or with the page's name.
fn hull_anchor(href: &str) -> Option<&str> {
    let (page, target) = href.split_once('#')?;
    (page.is_empty() || page == "/Ship_designer").then_some(target)
}
