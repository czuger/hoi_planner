use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::domain::{
    TankChassis, TankDesigner, TankModule, TankSlot, TankUpgrade, TechnologyCatalog, UpgradeTier,
};
use crate::wiki::designer_table::{
    NUMBER, Research, anchor, cell_text, column, cost, row_id, rows, special_project,
};
use crate::wiki::html_table::{TableRow, section_tree};
use crate::wiki::html_tree::HtmlTree;
use crate::wiki::politics_entry::picture_links;

// safe: the pattern is a compile-time constant.
static LEVEL_COST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Production Cost:\s*\+?(\d+(?:\.\d+)?)").expect("valid regex"));

/// The chassis types a module can name, as the page writes them.
const CHASSIS_KINDS: [&str; 6] = [
    "Light",
    "Medium",
    "Heavy",
    "Super-Heavy",
    "Modern",
    "Amphibious",
];

/// The sizes of turrets and weapons, smallest first.
const SIZES: [&str; 4] = ["Small", "Medium", "Heavy", "Super-Heavy"];

/// One table of modules: the heading it opens with, the one after it, the slot its modules go
/// into, their family, and the chassis they fit when the page says so in words rather than in
/// a column (non-tracked suspensions are only for light chassis, flamethrowers for light,
/// medium and heavy ones).
struct ModuleSection {
    start: &'static str,
    end: &'static str,
    slot: TankSlot,
    family: &'static str,
    chassis: &'static [&'static str],
}

const MODULE_SECTIONS: [ModuleSection; 10] = [
    section("Engine_types", "Engine_upgrades", TankSlot::Engine, "", &[]),
    section(
        "Tracked_suspension",
        "Non-tracked_suspension",
        TankSlot::Suspension,
        "tracked",
        &[],
    ),
    section(
        "Non-tracked_suspension",
        "Armor",
        TankSlot::Suspension,
        "non_tracked",
        &["Light"],
    ),
    section("Armor_types", "Armor_upgrades", TankSlot::Armor, "", &[]),
    section("Turret", "Weapons", TankSlot::Turret, "", &[]),
    section(
        "Small_Armaments",
        "Flamethrowers",
        TankSlot::Weapon,
        "armament",
        &[],
    ),
    section(
        "Flamethrowers",
        "Land_Cruiser_Weapons",
        TankSlot::Weapon,
        "flamethrower",
        &["Light", "Medium", "Heavy"],
    ),
    section(
        "Secondary_Turrets",
        "Tank_Radios",
        TankSlot::Special,
        "secondary_turret",
        &[],
    ),
    section(
        "Tank_Radios",
        "Tank_Special_Modules",
        TankSlot::Special,
        "radio",
        &[],
    ),
    section(
        "Tank_Special_Modules",
        "Tank_Unique_Special_Modules",
        TankSlot::Special,
        "special",
        &[],
    ),
];

/// The unique special modules: a table of its own, as each goes on a design once.
const UNIQUE_SECTION: ModuleSection = section(
    "Tank_Unique_Special_Modules",
    "Land_Cruiser_Special_Features",
    TankSlot::Special,
    "unique",
    &[],
);

const fn section(
    start: &'static str,
    end: &'static str,
    slot: TankSlot,
    family: &'static str,
    chassis: &'static [&'static str],
) -> ModuleSection {
    ModuleSection {
        start,
        end,
        slot,
        family,
        chassis,
    }
}

/// The tank designer of the saved page, its prerequisites resolved against the research tree.
#[derive(Debug, Clone, PartialEq)]
pub struct TankDesignerPage {
    /// The chassis, modules and upgrades.
    pub designer: TankDesigner,
    /// The prerequisites no technology answers to, which were dropped.
    pub unknown: Vec<String>,
}

/// Reads the tank designer page: its tank chassis, the modules of each slot and the engine and
/// armor upgrades. The Land Cruiser's chassis and modules are left out, and so is a module
/// whose prerequisites name no technology (another country's focus).
pub fn parse_tank_designer(markup: &str, technologies: &TechnologyCatalog) -> TankDesignerPage {
    let mut reading = Reading {
        research: Research::new(technologies),
    };
    let chassis = reading.chassis(markup);
    let mut modules = Vec::new();
    for section in MODULE_SECTIONS.iter().chain([&UNIQUE_SECTION]) {
        reading.modules(markup, section, &mut modules);
    }
    let upgrades = [
        ("Engine_upgrades", "Suspension", TankSlot::Engine),
        ("Armor_upgrades", "Turret", TankSlot::Armor),
    ]
    .into_iter()
    .filter_map(|(start, end, slot)| reading.upgrade(markup, start, end, slot))
    .collect();
    TankDesignerPage {
        designer: TankDesigner::new(chassis, modules, upgrades),
        unknown: reading.research.unknown,
    }
}

/// What the page has given so far, and the research tree its links are resolved against.
struct Reading<'a> {
    research: Research<'a>,
}

impl Reading<'_> {
    fn chassis(&mut self, markup: &str) -> Vec<TankChassis> {
        let tree = section_tree(
            markup,
            &anchor("Tank_Chassis"),
            &anchor("Land_Cruiser_Chassis"),
        );
        let mut chassis = Vec::new();
        for row in rows(&tree) {
            let Some(name_cell) = column(&row, "Chassis") else {
                continue;
            };
            let name = cell_text(&tree, name_cell);
            let (icon, icon_page) = picture_links(&tree, column(&row, ""));
            chassis.push(TankChassis {
                id: row_id(&tree, name_cell, &name),
                name,
                icon: icon.unwrap_or_default(),
                icon_page: icon_page.unwrap_or_default(),
                kind: column(&row, "Type")
                    .map(|c| cell_text(&tree, c))
                    .unwrap_or_default(),
                cost: column(&row, "Production Cost").map_or(0.0, |c| cost(&tree, c).0),
                requires: self
                    .research
                    .requires(&tree, column(&row, "Prerequisites"))
                    .unwrap_or_default(),
                position: chassis.len() as i64,
            });
        }
        chassis
    }

    fn modules(&mut self, markup: &str, section: &ModuleSection, modules: &mut Vec<TankModule>) {
        let tree = section_tree(markup, &anchor(section.start), &anchor(section.end));
        let mut seen: HashSet<String> = modules.iter().map(|m| m.id.clone()).collect();
        for row in rows(&tree) {
            let Some(name_cell) = column(&row, "Module") else {
                continue;
            };
            let prerequisites = column(&row, "Prerequisites");
            let special_project = special_project(&tree, prerequisites);
            let requires = if special_project.is_empty() {
                let Some(requires) = self.research.requires(&tree, prerequisites) else {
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
            modules.push(TankModule {
                id,
                name,
                icon: icon.unwrap_or_default(),
                icon_page: icon_page.unwrap_or_default(),
                slot: section.slot,
                family: section.family.to_string(),
                chassis: allowed_chassis(&tree, &row, section),
                size: size(&tree, &row),
                cost: flat,
                cost_percent: percent,
                default: column(&row, "Design Cost")
                    .is_some_and(|c| cell_text(&tree, c).contains("Default type")),
                requires,
                special_project,
                position: modules.len() as i64,
            });
        }
    }

    fn upgrade(
        &mut self,
        markup: &str,
        start: &str,
        end: &str,
        slot: TankSlot,
    ) -> Option<TankUpgrade> {
        let tree = section_tree(markup, &anchor(start), &anchor(end));
        let mut cost_per_level = None;
        let mut tiers = Vec::new();
        for row in rows(&tree) {
            let Some(levels) = row
                .iter()
                .find(|(h, _)| h.ends_with("Upgrade Levels"))
                .map(|(_, c)| *c)
            else {
                continue;
            };
            if cost_per_level.is_none() {
                cost_per_level = column(&row, "Effects per Upgrade Level").and_then(|c| {
                    LEVEL_COST
                        .captures(&tree.text(c))
                        .and_then(|m| m[1].parse().ok())
                });
            }
            let Some(up_to) = NUMBER
                .find_iter(&cell_text(&tree, levels))
                .last()
                .and_then(|n| n.as_str().parse().ok())
            else {
                continue;
            };
            let requires = self
                .research
                .requires(&tree, column(&row, "Prerequisites"))
                .unwrap_or_default();
            tiers.push(UpgradeTier { up_to, requires });
        }
        (!tiers.is_empty()).then(|| TankUpgrade {
            slot,
            cost_per_level: cost_per_level.unwrap_or(0.0),
            tiers,
        })
    }
}

/// The chassis a module fits: its Allowed Chassis column when it has one, what the page says
/// of its whole table otherwise.
fn allowed_chassis(tree: &HtmlTree, row: &TableRow, section: &ModuleSection) -> Vec<String> {
    match column(row, "Allowed Chassis") {
        Some(cell) => cell_text(tree, cell)
            .split_whitespace()
            .filter_map(|word| {
                CHASSIS_KINDS
                    .iter()
                    .find(|kind| kind.eq_ignore_ascii_case(word))
            })
            .map(|kind| kind.to_string())
            .collect(),
        None => section
            .chassis
            .iter()
            .map(|kind| kind.to_string())
            .collect(),
    }
}

/// A turret's largest armament or a weapon's size, spelled as a chassis type.
fn size(tree: &HtmlTree, row: &TableRow) -> String {
    let Some(cell) = column(row, "Max Armament Size").or_else(|| column(row, "Weapon Size")) else {
        return String::new();
    };
    let said = cell_text(tree, cell);
    SIZES
        .iter()
        .find(|size| size.eq_ignore_ascii_case(&said))
        .map(|size| size.to_string())
        .unwrap_or_default()
}
