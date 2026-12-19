use chrono::{Datelike, NaiveDate};

use crate::domain::{
    EchoChange, EchoConstruction, EchoDesign, EchoDoctrine, EchoEvent, EchoProduction, EchoRow,
    EventKind, PlanFile, parse_start,
};

/// The months as the page writes them (`months` in `static/common.js`).
const MONTHS: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
    "déc.",
];

/// A plan as plain text, to be copied and pasted: one numbered line per focus, its date and
/// name, then its technologies, staff, production lines, construction projects, doctrines,
/// events, decisions and comments on indented lines.
///
/// It is written from the file's readable echo, so the dates are the server's and the ids the
/// catalog has lost are left out. Nothing reads it back.
pub fn plan_text(file: &PlanFile) -> String {
    let name = file
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("Plan");
    let start = french_date(parse_start(file.start_date.as_deref()));
    let mut text = format!("{name} — début {start}\n\n");
    for row in &file.focuses {
        text.push_str(&focus_block(row, file.days_per_focus));
    }
    text
}

/// One focus's line, followed by the lines of what is attached to it.
fn focus_block(row: &EchoRow, days_per_focus: i64) -> String {
    let number = format!("{}. ", row.position);
    let date = NaiveDate::parse_from_str(&row.completes_on, "%Y-%m-%d")
        .map(french_date)
        .unwrap_or_else(|_| row.completes_on.clone());
    let mut block = format!("{number}{date} — {}", row.name);
    if row.days != days_per_focus {
        block.push_str(&format!(" ({} j)", row.days));
    }
    block.push('\n');

    let technologies: Vec<String> = row
        .technologies
        .iter()
        .map(|technology| match &technology.designer {
            Some(designer) => format!("{} ({designer})", technology.name),
            None => technology.name.clone(),
        })
        .collect();
    let staff: Vec<String> = row
        .staff
        .iter()
        .map(|member| format!("{} ({})", member.name, member.post))
        .collect();
    let designs: Vec<String> = row.designs.iter().map(design).collect();
    let production: Vec<String> = row.production.iter().map(production_line).collect();
    let construction: Vec<String> = row.construction.iter().map(project).collect();
    let doctrines: Vec<String> = row.doctrines.iter().map(doctrine).collect();
    let events = of_kind(&row.events, EventKind::Event);
    let decisions = of_kind(&row.events, EventKind::Decision);
    let comments: Vec<String> = row.comments.iter().map(|c| one_line(c)).collect();
    let indent = " ".repeat(number.chars().count());
    for (label, items) in [
        ("Technologies", technologies.join(", ")),
        ("État-major", staff.join(", ")),
        ("Conceptions", designs.join(" ; ")),
        ("Production", production.join(", ")),
        ("Construction", construction.join(", ")),
        ("Doctrines", doctrines.join(", ")),
        ("Événements", events.join(", ")),
        ("Décisions", decisions.join(", ")),
        ("Commentaires", comments.join(" ; ")),
    ] {
        if !items.is_empty() {
            block.push_str(&format!("{indent}{label} : {items}\n"));
        }
    }
    block
}

/// A tank or aircraft design: `Panzer III (Basic Medium Tank Chassis : Gasoline Engine, Basic Radio,
/// moteur +3) · coût 6.05`.
fn design(design: &EchoDesign) -> String {
    let mut parts = design.modules.clone();
    if design.engine_level > 0 {
        parts.push(format!("moteur +{}", design.engine_level));
    }
    if design.armor_level > 0 {
        parts.push(format!("blindage +{}", design.armor_level));
    }
    let what = if parts.is_empty() {
        design.chassis.clone()
    } else {
        format!("{} : {}", design.chassis, parts.join(", "))
    };
    format!("{} ({what}) · coût {}", design.name, design.cost)
}

/// What a focus does to a production line: `10 usines · Weapons I (Rheinmetall)` when it
/// starts it (`chantiers` for a hull), `Weapons I → Weapons II : 5 → 10 usines, concepteur
/// Rheinmetall` when it changes it, `Weapons I arrêtée` when it stops it.
fn production_line(line: &EchoProduction) -> String {
    match line.change {
        EchoChange::New => {
            let mut text = format!("{} · {}", factories(line.factories, line.naval), line.name);
            if let Some(designer) = &line.designer {
                text.push_str(&format!(" ({designer})"));
            }
            text
        }
        EchoChange::Stopped => format!("{} arrêtée", line.name),
        EchoChange::Changed => changed_line(line),
    }
}

/// `Weapons I → Weapons II : 5 → 10 usines, concepteur Rheinmetall`, each part only when it
/// changes.
fn changed_line(line: &EchoProduction) -> String {
    let mut text = match &line.name_before {
        Some(before) => format!("{before} → {}", line.name),
        None => line.name.clone(),
    };
    let mut parts = Vec::new();
    if let Some(before) = line.factories_before {
        parts.push(format!(
            "{before} → {}",
            factories(line.factories, line.naval)
        ));
    }
    if line.designer_changed {
        parts.push(match &line.designer {
            Some(designer) => format!("concepteur {designer}"),
            None => "sans concepteur".to_string(),
        });
    }
    if !parts.is_empty() {
        text.push_str(&format!(" : {}", parts.join(", ")));
    }
    text
}

/// What a focus does to a construction project: `Civilian factory ×3 (Moselland) · 15 usines
/// civiles` when it starts it, `Civilian factory (Moselland) : 10 → 15 usines civiles, ×2 → ×3`
/// when it changes it, `Civilian factory (Moselland) arrêtée` when it stops it.
fn project(project: &EchoConstruction) -> String {
    let what = format!("{} ({})", project.name, project.state);
    match project.change {
        EchoChange::New => format!(
            "{}{} ({}) · {}",
            project.name,
            times(project.levels),
            project.state,
            civilian_factories(project.factories)
        ),
        EchoChange::Stopped => format!("{what} arrêtée"),
        EchoChange::Changed => {
            let mut parts = Vec::new();
            if let Some(before) = &project.state_before {
                parts.push(format!("{before} → {}", project.state));
            }
            if let Some(before) = project.levels_before {
                parts.push(format!("×{before} → ×{}", project.levels));
            }
            if let Some(before) = project.factories_before {
                parts.push(format!(
                    "{before} → {}",
                    civilian_factories(project.factories)
                ));
            }
            if parts.is_empty() {
                what
            } else {
                format!("{what} : {}", parts.join(", "))
            }
        }
    }
}

/// ` ×3` for several levels, nothing for one.
fn times(levels: i64) -> String {
    if levels > 1 {
        format!(" ×{levels}")
    } else {
        String::new()
    }
}

/// `15 usines civiles`, `1 usine civile`.
fn civilian_factories(count: i64) -> String {
    match count {
        0 | 1 => format!("{count} usine civile"),
        _ => format!("{count} usines civiles"),
    }
}

/// `10 usines`, `1 chantier`.
fn factories(count: i64, naval: bool) -> String {
    let kind = match (naval, count) {
        (true, 0 | 1) => "chantier",
        (true, _) => "chantiers",
        (false, 0 | 1) => "usine",
        (false, _) => "usines",
    };
    format!("{count} {kind}")
}

/// `Wolfpacks (Mer › Submarines)`, or `Mobile Warfare (Terre)` for a grand doctrine.
fn doctrine(doctrine: &EchoDoctrine) -> String {
    match &doctrine.track {
        Some(track) => format!("{} ({} › {track})", doctrine.name, doctrine.folder),
        None => format!("{} ({})", doctrine.name, doctrine.folder),
    }
}

/// The events or the decisions of a line, an event followed by its chosen option.
fn of_kind(events: &[EchoEvent], kind: EventKind) -> Vec<String> {
    events
        .iter()
        .filter(|event| event.kind == kind)
        .map(|event| match &event.option {
            Some(option) => format!("{} → « {option} »", event.name),
            None => event.name.clone(),
        })
        .collect()
}

/// A comment's line breaks as ` / `, so that a focus stays a block of single lines.
fn one_line(comment: &str) -> String {
    comment
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

/// `5 févr. 1936`, as the page dates its lines.
fn french_date(date: NaiveDate) -> String {
    format!(
        "{} {} {}",
        date.day(),
        MONTHS[date.month0() as usize],
        date.year()
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::domain::{
        Building, BuildingCatalog, Catalog, Catalogs, ConstructionProject, Doctrine,
        DoctrineCatalog, Equipment, EquipmentCatalog, Focus, GameEvent, GameEventCatalog,
        GermanState, GermanStateCatalog, PlanFields, ProductionLine, StaffCatalog, StaffMember,
        Technology, TechnologyCatalog,
    };

    fn focus(id: &str, name: &str) -> Focus {
        Focus {
            id: id.to_string(),
            name: name.to_string(),
            icon: String::new(),
            icon_page: String::new(),
            section: "S".to_string(),
            position: 0,
            requires: Vec::new(),
            excludes: Vec::new(),
            description: String::new(),
            effects: Vec::new(),
        }
    }

    fn catalog() -> Catalog {
        Catalog::new(vec![
            focus("Rhineland", "Remilitarize the Rhineland"),
            focus("Anschluss", "Anschluss"),
        ])
    }

    fn technologies() -> TechnologyCatalog {
        TechnologyCatalog::new(vec![Technology {
            id: "Construction_I".to_string(),
            name: "Construction I".to_string(),
            icon: String::new(),
            icon_page: String::new(),
            domain: "Industrie".to_string(),
            section: "Construction".to_string(),
            position: 0,
            year: Some(1936),
            base_days: Some(220),
            requires: Vec::new(),
            excludes: Vec::new(),
            starting: Vec::new(),
        }])
    }

    fn staff() -> StaffCatalog {
        let member = |id: &str, name: &str, section: &str| StaffMember {
            id: id.to_string(),
            name: name.to_string(),
            icon: String::new(),
            icon_page: String::new(),
            section: section.to_string(),
            position: 0,
            requires: Vec::new(),
            excludes: Vec::new(),
        };
        StaffCatalog::new(vec![
            member("Heinz_Guderian__Theorists", "Heinz Guderian", "Theorists"),
            member("Porsche", "Porsche", "Tank designers"),
        ])
    }

    fn equipment() -> EquipmentCatalog {
        let item = |id: &str, name: &str, naval: bool| Equipment {
            id: id.to_string(),
            name: name.to_string(),
            icon: String::new(),
            icon_page: String::new(),
            technology: "Construction_I".to_string(),
            domain: "Infanterie".to_string(),
            cost: 0.5,
            naval,
            position: 0,
        };
        EquipmentCatalog::new(vec![
            item("Weapons_I", "Weapons I", false),
            item("1936_Destroyer", "1936 Destroyer", true),
        ])
    }

    fn line(id: &str, equipment: &str, factories: i64, designer: Option<&str>) -> ProductionLine {
        ProductionLine {
            line: id.to_string(),
            equipment: equipment.to_string(),
            factories,
            designer: designer.map(ToString::to_string),
        }
    }

    fn fields(focus_ids: &[&str]) -> PlanFields {
        PlanFields {
            focus_ids: focus_ids.iter().map(ToString::to_string).collect(),
            start_date: Some("1936-01-01".to_string()),
            days_per_focus: 35,
            focus_days: BTreeMap::from([("Anschluss".to_string(), 70)]),
            ..PlanFields::empty()
        }
    }

    fn doctrines() -> DoctrineCatalog {
        let doctrine = |id: &str, folder: &str, track: Option<&str>| Doctrine {
            id: id.to_string(),
            name: id.replace('_', " "),
            icon: String::new(),
            icon_page: String::new(),
            folder: folder.to_string(),
            track: track.map(ToString::to_string),
            effects: Vec::new(),
            milestones: Vec::new(),
            restricted_to: None,
            starting: false,
            position: 0,
        };
        DoctrineCatalog::new(vec![
            doctrine("Mobile_Warfare", "Terre", None),
            doctrine("Wolfpacks", "Mer", Some("Submarines")),
        ])
    }

    fn events() -> GameEventCatalog {
        let event = |id: &str, name: &str, kind: EventKind, options: &[&str]| GameEvent {
            id: id.to_string(),
            name: name.to_string(),
            kind,
            section: "S".to_string(),
            icon: String::new(),
            options: options.iter().map(ToString::to_string).collect(),
            cost: None,
            requires: Vec::new(),
            position: 0,
        };
        GameEventCatalog::new(vec![
            event("germany.4", "Anschluss", EventKind::Event, &["Yes", "No"]),
            event("germany.5", "Munich", EventKind::Event, &["Yes"]),
            event("GER_norwegen", "Norwegen", EventKind::Decision, &[]),
        ])
    }

    fn buildings() -> BuildingCatalog {
        BuildingCatalog::new(vec![Building {
            id: "Civilian_factory".to_string(),
            name: "Civilian factory".to_string(),
            icon: String::new(),
            icon_page: String::new(),
            group: "Industrie".to_string(),
            cost: "10800".to_string(),
            max_level: "20".to_string(),
            position: 0,
        }])
    }

    fn state(id: &str, name: &str, position: i64) -> GermanState {
        GermanState {
            id: id.to_string(),
            name: name.to_string(),
            category: "city".to_string(),
            infrastructure: 4,
            slots: 6,
            military: 1,
            dockyards: 0,
            civilian: 2,
            position,
        }
    }

    fn states() -> GermanStateCatalog {
        GermanStateCatalog::new(vec![
            state("50", "Rheinland", 0),
            state("51", "Moselland", 1),
        ])
    }

    fn project(id: &str, state: &str, levels: i64, factories: i64) -> ConstructionProject {
        ConstructionProject {
            project: id.to_string(),
            building: "Civilian_factory".to_string(),
            state: state.to_string(),
            levels,
            factories,
        }
    }

    fn text_of(name: Option<&str>, plan: PlanFields, catalog: &Catalog) -> String {
        let catalogs = Catalogs {
            focuses: catalog.clone(),
            technologies: technologies(),
            staff: staff(),
            equipment: equipment(),
            doctrines: doctrines(),
            events: events(),
            buildings: buildings(),
            states: states(),
            tank_designer: Default::default(),
            aircraft_designer: Default::default(),
            ship_designer: Default::default(),
        };
        plan_text(&PlanFile::new(
            name.map(ToString::to_string),
            plan,
            &catalogs,
        ))
    }

    fn attach(plan: &mut PlanFields, focus_id: &str, comments: &[&str]) {
        let focus_id = focus_id.to_string();
        plan.focus_technologies
            .insert(focus_id.clone(), vec!["Construction_I".to_string()]);
        plan.focus_staff.insert(
            focus_id.clone(),
            vec!["Heinz_Guderian__Theorists".to_string()],
        );
        plan.focus_comments
            .insert(focus_id, comments.iter().map(ToString::to_string).collect());
    }

    #[test]
    fn a_plan_reads_as_a_numbered_list() {
        let mut plan = fields(&["Rhineland", "Anschluss"]);
        attach(&mut plan, "Rhineland", &["garder 2 PP"]);
        assert_eq!(
            text_of(Some("Barbarossa rush"), plan, &catalog()),
            "Barbarossa rush — début 1 janv. 1936\n\
             \n\
             1. 5 févr. 1936 — Remilitarize the Rhineland\n   \
             Technologies : Construction I\n   \
             État-major : Heinz Guderian (Theorists)\n   \
             Commentaires : garder 2 PP\n\
             2. 15 avr. 1936 — Anschluss (70 j)\n"
        );
    }

    #[test]
    fn a_plan_with_no_name_is_called_plan() {
        for name in [None, Some(""), Some("   ")] {
            let text = text_of(name, fields(&[]), &catalog());
            assert_eq!(text, "Plan — début 1 janv. 1936\n\n");
        }
    }

    #[test]
    fn the_term_is_only_written_when_it_differs_from_the_plans() {
        let mut plan = fields(&["Anschluss"]);
        plan.days_per_focus = 70;
        let text = text_of(None, plan, &catalog());
        assert!(text.contains("— Anschluss\n"));
    }

    #[test]
    fn comments_are_joined_and_kept_on_one_line() {
        let mut plan = fields(&["Rhineland"]);
        attach(&mut plan, "Rhineland", &["un\ndeux\n", "trois"]);
        let text = text_of(None, plan, &catalog());
        assert!(text.contains("   Commentaires : un / deux ; trois\n"));
    }

    #[test]
    fn attached_lines_align_past_the_ninth_focus() {
        let catalog = Catalog::new(
            (1..=10)
                .map(|n| focus(&format!("F{n}"), &format!("Focus {n}")))
                .collect(),
        );
        let ids: Vec<String> = (1..=10).map(|n| format!("F{n}")).collect();
        let mut plan = fields(&ids.iter().map(String::as_str).collect::<Vec<_>>());
        attach(&mut plan, "F10", &[]);
        let text = text_of(None, plan, &catalog);
        assert!(
            text.contains("\n10. 16 déc. 1936 — Focus 10\n    Technologies : Construction I\n")
        );
    }

    #[test]
    fn a_technology_names_its_designer() {
        let mut plan = fields(&["Rhineland"]);
        attach(&mut plan, "Rhineland", &[]);
        plan.technology_designers
            .insert("Construction_I".to_string(), "Porsche".to_string());
        let text = text_of(None, plan, &catalog());
        assert!(text.contains("   Technologies : Construction I (Porsche)\n"));
    }

    #[test]
    fn production_lines_say_how_many_factories_or_dockyards_and_who_runs_them() {
        let mut plan = fields(&["Rhineland"]);
        plan.focus_production.insert(
            "Rhineland".to_string(),
            vec![
                line("l1", "Weapons_I", 10, Some("Porsche")),
                line("l2", "Weapons_I", 1, None),
                line("l3", "1936_Destroyer", 3, None),
            ],
        );
        attach(&mut plan, "Rhineland", &["note"]);
        let text = text_of(None, plan, &catalog());
        assert!(text.contains(
            "   État-major : Heinz Guderian (Theorists)\n   \
             Production : 10 usines · Weapons I (Porsche), 1 usine · Weapons I, \
             3 chantiers · 1936 Destroyer\n   \
             Commentaires : note\n"
        ));
    }

    #[test]
    fn a_later_focus_says_what_it_changes_on_a_line_and_which_it_stops() {
        let mut plan = fields(&["Rhineland", "Anschluss"]);
        plan.focus_production.insert(
            "Rhineland".to_string(),
            vec![
                line("l1", "Weapons_I", 5, None),
                line("l2", "1936_Destroyer", 3, None),
            ],
        );
        plan.focus_production.insert(
            "Anschluss".to_string(),
            vec![
                line("l1", "Weapons_I", 10, Some("Porsche")),
                line("l2", "1936_Destroyer", 0, None),
            ],
        );
        let text = text_of(None, plan, &catalog());
        assert!(text.contains(
            "   Production : Weapons I : 5 → 10 usines, concepteur Porsche, 1936 Destroyer arrêtée\n"
        ));
    }

    #[test]
    fn construction_says_what_is_built_where_and_with_how_many_civilian_factories() {
        let mut plan = fields(&["Rhineland", "Anschluss"]);
        plan.focus_construction.insert(
            "Rhineland".to_string(),
            vec![project("c1", "50", 3, 15), project("c2", "51", 1, 5)],
        );
        plan.focus_construction.insert(
            "Anschluss".to_string(),
            vec![project("c1", "51", 2, 10), project("c2", "51", 1, 0)],
        );
        let text = text_of(None, plan, &catalog());
        assert!(text.contains(
            "   Construction : Civilian factory ×3 (Rheinland) · 15 usines civiles, \
             Civilian factory (Moselland) · 5 usines civiles\n"
        ));
        assert!(text.contains(
            "   Construction : Civilian factory (Moselland) : Rheinland → Moselland, ×3 → ×2, \
             15 → 10 usines civiles, Civilian factory (Moselland) arrêtée\n"
        ));
    }

    #[test]
    fn doctrines_events_and_decisions_have_a_line_each_before_the_comments() {
        let mut plan = fields(&["Rhineland"]);
        plan.focus_doctrines.insert(
            "Rhineland".to_string(),
            vec!["Mobile_Warfare".to_string(), "Wolfpacks".to_string()],
        );
        plan.focus_events.insert(
            "Rhineland".to_string(),
            vec![
                "GER_norwegen".to_string(),
                "germany.4".to_string(),
                "germany.5".to_string(),
            ],
        );
        plan.event_options.insert("germany.4".to_string(), 1);
        plan.focus_comments
            .insert("Rhineland".to_string(), vec!["note".to_string()]);
        let text = text_of(None, plan, &catalog());
        assert!(text.contains(
            "   Doctrines : Mobile Warfare (Terre), Wolfpacks (Mer › Submarines)\n   \
             Événements : Anschluss → « No », Munich\n   \
             Décisions : Norwegen\n   \
             Commentaires : note\n"
        ));
    }

    #[test]
    fn what_the_catalogs_lost_is_left_out() {
        let mut plan = fields(&["Gone", "Rhineland"]);
        plan.focus_technologies
            .insert("Rhineland".to_string(), vec!["Gone".to_string()]);
        let text = text_of(None, plan, &catalog());
        assert_eq!(
            text,
            "Plan — début 1 janv. 1936\n\n1. 5 févr. 1936 — Remilitarize the Rhineland\n"
        );
    }

    #[test]
    fn dates_are_written_in_french() {
        let date = NaiveDate::from_ymd_opt(1939, 8, 23).unwrap();
        assert_eq!(french_date(date), "23 août 1939");
    }
}
