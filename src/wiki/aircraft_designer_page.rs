use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::domain::{AirModule, AirSlot, AircraftDesigner, Airframe, FrameRule, TechnologyCatalog};
use crate::wiki::designer_table::{
    NUMBER, Research, anchor, cell_text, column, cost, row_id, rows, special_project,
};
use crate::wiki::html_table::{TableRow, section_tree};
use crate::wiki::html_tree::{HtmlTree, NodeId};
use crate::wiki::politics_entry::picture_links;
use crate::wiki::text::clean;

// safe: the patterns are compile-time constants.
static SLOT_COUNTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)\s*/\s*(\d+)").expect("valid regex"));
static GENERATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+[IVX]+$").expect("valid regex"));

/// The airframe sizes, as the page writes them.
const SIZES: [&str; 3] = ["Small", "Medium", "Large"];

/// The tables of airframes the designer takes, each with its size; the *Other Airframes* are
/// self-contained designs.
const AIRFRAME_SECTIONS: [(&str, &str, &str); 3] = [
    ("Small_Airframes", "Medium_Airframes", "Small"),
    ("Medium_Airframes", "Large_Airframes", "Medium"),
    ("Large_Airframes", "Other_Airframes", "Large"),
];

/// How a table's modules may be carried more than once on one design.
#[derive(Clone, Copy)]
enum Repeat {
    /// As many as there are slots.
    Free,
    /// One of each module.
    Once,
    /// One of each type, whatever its generation (Radar I or Radar II).
    OncePerType,
}

/// One table of modules: the heading it opens with, the one after it, the slot its modules go
/// into, whether they can be the main armament, and how often one design carries them.
struct ModuleSection {
    start: &'static str,
    end: &'static str,
    slot: AirSlot,
    main: bool,
    repeat: Repeat,
}

const fn section(
    start: &'static str,
    end: &'static str,
    slot: AirSlot,
    main: bool,
    repeat: Repeat,
) -> ModuleSection {
    ModuleSection {
        start,
        end,
        slot,
        main,
        repeat,
    }
}

const MODULE_SECTIONS: [ModuleSection; 13] = [
    section(
        "Engine_modules",
        "Weapon_modules",
        AirSlot::Engine,
        false,
        Repeat::Free,
    ),
    section(
        "Fighter_Weapons",
        "Close_Air_Support_Weapons",
        AirSlot::Weapon,
        true,
        Repeat::Free,
    ),
    section(
        "Close_Air_Support_Weapons",
        "Naval_Bomber_Weapons",
        AirSlot::Weapon,
        true,
        Repeat::Free,
    ),
    section(
        "Naval_Bomber_Weapons",
        "Tactical_Bomber_Weapons",
        AirSlot::Weapon,
        true,
        Repeat::Free,
    ),
    section(
        "Tactical_Bomber_Weapons",
        "Strategic_Bomber_Weapons",
        AirSlot::Weapon,
        true,
        Repeat::Free,
    ),
    section(
        "Strategic_Bomber_Weapons",
        "Recon_Equipment",
        AirSlot::Weapon,
        true,
        Repeat::Free,
    ),
    section(
        "Recon_Equipment",
        "Secondary_Weapons",
        AirSlot::Weapon,
        true,
        Repeat::Free,
    ),
    section(
        "Secondary_Weapons",
        "Auxiliary_modules",
        AirSlot::Weapon,
        false,
        Repeat::Free,
    ),
    section(
        "Special_modules",
        "Unique_special_modules",
        AirSlot::Special,
        false,
        Repeat::Free,
    ),
    section(
        "Unique_special_modules",
        "Naval_modules",
        AirSlot::Special,
        false,
        Repeat::Once,
    ),
    section(
        "Naval_modules",
        "Electronics",
        AirSlot::Special,
        false,
        Repeat::Once,
    ),
    section(
        "Electronics",
        "Defense_turrets",
        AirSlot::Special,
        false,
        Repeat::OncePerType,
    ),
    section(
        "Defense_turrets",
        "References",
        AirSlot::Special,
        false,
        Repeat::Free,
    ),
];

/// The aircraft designer of the saved page, its prerequisites resolved against the research
/// tree.
#[derive(Debug, Clone, PartialEq)]
pub struct AircraftDesignerPage {
    /// The airframes and modules.
    pub designer: AircraftDesigner,
    /// The prerequisites no technology answers to, which were dropped.
    pub unknown: Vec<String>,
}

/// Reads the aircraft designer page: its small, medium and large airframes, with their weapon
/// and special slots, and the modules of each table, with the airframes they fit. A module whose
/// prerequisites name no technology is left out.
pub fn parse_aircraft_designer(
    markup: &str,
    technologies: &TechnologyCatalog,
) -> AircraftDesignerPage {
    let mut research = Research::new(technologies);
    let mut airframes = Vec::new();
    for (start, end, size) in AIRFRAME_SECTIONS {
        let tree = section_tree(markup, &anchor(start), &anchor(end));
        for row in rows(&tree) {
            if let Some(airframe) = read_airframe(&tree, &row, size, airframes.len(), &mut research)
            {
                airframes.push(airframe);
            }
        }
    }
    let mut modules = Vec::new();
    for section in &MODULE_SECTIONS {
        read_modules(markup, section, &mut modules, &mut research);
    }
    AircraftDesignerPage {
        designer: AircraftDesigner::new(airframes, modules),
        unknown: research.unknown,
    }
}

fn read_airframe(
    tree: &HtmlTree,
    row: &TableRow,
    size: &str,
    position: usize,
    research: &mut Research,
) -> Option<Airframe> {
    let name_cell = column(row, "Airframe")?;
    let name = cell_text(tree, name_cell);
    let counts = column(row, "Modules").map(|c| cell_text(tree, c))?;
    let counts = SLOT_COUNTS.captures(&counts)?;
    let prerequisites = column(row, "Prerequisites");
    let special_project = special_project(tree, prerequisites);
    let requires = if special_project.is_empty() {
        research.requires(tree, prerequisites)?
    } else {
        Vec::new()
    };
    let (icon, icon_page) = picture_links(tree, column(row, ""));
    Some(Airframe {
        id: row_id(tree, name_cell, &name),
        icon: icon.unwrap_or_default(),
        icon_page: icon_page.unwrap_or_default(),
        size: size.to_string(),
        carrier: name.contains("Carrier"),
        supersonic: name.contains("Supersonic"),
        name,
        cost: column(row, "Production Cost").map_or(0.0, |c| cost(tree, c).0),
        weight: first_number(tree, column(row, "Weight")),
        weapon_slots: counts[1].parse().unwrap_or(0),
        special_slots: counts[2].parse().unwrap_or(0),
        requires,
        special_project,
        position: position as i64,
    })
}

fn read_modules(
    markup: &str,
    section: &ModuleSection,
    modules: &mut Vec<AirModule>,
    research: &mut Research,
) {
    let tree = section_tree(markup, &anchor(section.start), &anchor(section.end));
    let mut seen: HashSet<String> = modules.iter().map(|m| m.id.clone()).collect();
    for row in rows(&tree) {
        let Some(name_cell) = column(&row, "Module").or_else(|| column(&row, "Type")) else {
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
            id = format!("{id}__{}", section.start);
            seen.insert(id.clone());
        }
        let (icon, icon_page) = picture_links(&tree, column(&row, ""));
        let (flat, percent) =
            column(&row, "Production Cost").map_or((0.0, 0.0), |c| cost(&tree, c));
        modules.push(AirModule {
            id,
            icon: icon.unwrap_or_default(),
            icon_page: icon_page.unwrap_or_default(),
            slot: section.slot,
            family: section.start.to_string(),
            frames: frames(&tree, column(&row, "Eligible Frames")),
            main: section.main,
            unique: unique(&name, section.repeat),
            name,
            cost: flat,
            cost_percent: percent,
            weight: first_number(&tree, column(&row, "Weight")),
            thrust: first_number(&tree, column(&row, "Thrust")),
            requires,
            special_project,
            position: modules.len() as i64,
        });
    }
}

/// The airframes an *Eligible Frames* cell lets a module go on, one rule per item of its list.
fn frames(tree: &HtmlTree, cell: Option<NodeId>) -> Vec<FrameRule> {
    let Some(cell) = cell else {
        return Vec::new();
    };
    tree.find(cell, "li")
        .into_iter()
        .map(|item| frame_rule(&clean(&tree.text(item))))
        .collect()
}

/// One item: `All Small except Carrier Airframes`, `All Medium as secondary armament`.
fn frame_rule(said: &str) -> FrameRule {
    let (frame, except) = said.split_once(" except ").unwrap_or((said, ""));
    let except = if except.contains("Carrier") {
        "carrier"
    } else if except.contains("Supersonic") {
        "supersonic"
    } else {
        ""
    };
    FrameRule {
        size: SIZES
            .iter()
            .find(|size| frame.split_whitespace().any(|word| word == **size))
            .map(|size| size.to_string())
            .unwrap_or_default(),
        except: except.to_string(),
        secondary: said.contains("secondary"),
    }
}

/// The name a design carries once at most, empty when it can be carried several times.
fn unique(name: &str, repeat: Repeat) -> String {
    match repeat {
        Repeat::Free => String::new(),
        Repeat::Once => name.to_string(),
        Repeat::OncePerType => GENERATION.replace(name, "").into_owned(),
    }
}

/// A cell's first number, zero when it has none: a weight may be followed by what it is on
/// some missions.
fn first_number(tree: &HtmlTree, cell: Option<NodeId>) -> f64 {
    cell.map(|c| cell_text(tree, c).replace(['–', '−'], "-"))
        .and_then(|text| NUMBER.find(&text).and_then(|n| n.as_str().parse().ok()))
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_of_eligible_frames_is_a_rule() {
        let rule = frame_rule("All Small except Carrier Airframes");
        assert_eq!(rule.size, "Small");
        assert_eq!(rule.except, "carrier");
        assert!(!rule.secondary);
        let rule = frame_rule("All Medium as secondary armament");
        assert_eq!(rule.size, "Medium");
        assert!(rule.secondary);
        assert_eq!(frame_rule("All Airframes").size, "");
        assert_eq!(
            frame_rule("All Small except Supersonic").except,
            "supersonic"
        );
    }

    #[test]
    fn electronics_are_carried_once_per_type() {
        assert_eq!(
            unique("Air-Air Radar II", Repeat::OncePerType),
            "Air-Air Radar"
        );
        assert_eq!(unique("Dive Brakes", Repeat::Once), "Dive Brakes");
        assert_eq!(unique("Armor Plates", Repeat::Free), "");
    }
}
