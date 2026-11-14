//! The research pages to a catalog. No real page is read: `common::technology_markup` builds the
//! few rows each test needs.

mod common;

use common::technology_markup::{
    battery_box, community_notice, dlc_off, dlc_on, excludes, heading, hull_box, item_box,
    link_on_page, link_to, link_to_listed, listed_item_box, module_box, one_of, row,
    row_with_anchors, row_with_effects, secret_row, secret_table, table, unit_box, wikitable,
};
use hoi4_planner::domain::{Equipment, Technology};
use hoi4_planner::wiki::{TechnologyPageSource, parse_equipment_pages, parse_technology_pages};

fn parse(markup: &str) -> Vec<Technology> {
    parse_technology_pages(&[TechnologyPageSource {
        domain: "Industrie",
        markup,
    }])
}

fn equipment_of(markup: &str) -> Vec<Equipment> {
    parse_equipment_pages(&[TechnologyPageSource {
        domain: "Infanterie",
        markup,
    }])
}

fn names(equipment: &[Equipment]) -> Vec<&str> {
    equipment.iter().map(|item| item.name.as_str()).collect()
}

fn find<'a>(technologies: &'a [Technology], id: &str) -> &'a Technology {
    technologies
        .iter()
        .find(|technology| technology.id == id)
        .unwrap_or_else(|| panic!("{id} is not in the catalog"))
}

fn ids(technologies: &[Technology]) -> Vec<&str> {
    technologies
        .iter()
        .map(|technology| technology.id.as_str())
        .collect()
}

#[test]
fn a_row_gives_the_name_the_links_the_year_and_the_research_time() {
    let page = heading(2, "Construction") + &wikitable(&[row("Construction I", 1936, "–")]);
    let technologies = parse(&page);

    let technology = &technologies[0];
    assert_eq!(technology.id, "Construction_I");
    assert_eq!(technology.name, "Construction I");
    assert_eq!(technology.domain, "Industrie");
    assert_eq!(technology.section, "Construction");
    assert_eq!(technology.year, Some(1936));
    assert_eq!(technology.base_days, Some(220));
    assert!(technology.requires.is_empty());
    assert_eq!(
        technology.icon,
        "https://hoi4.paradoxwikis.com/images/9/94/Construction_I.png"
    );
    assert_eq!(
        technology.icon_page,
        "https://hoi4.paradoxwikis.com/File:Construction_I.png"
    );
}

#[test]
fn a_table_is_recognized_by_its_columns_whatever_its_class() {
    let page = table("mildtable", &[row("Light Chassis", 1936, "–")])
        + "<table class=\"wikitable\"><tbody><tr><th>Modifier</th></tr>\
           <tr><td>Not a technology</td></tr></tbody></table>";
    assert_eq!(ids(&parse(&page)), ["Light_Chassis"]);
}

#[test]
fn a_table_nested_in_a_row_is_not_read() {
    let nested = table("mildtable", &[row("Stat block", 1936, "–")]);
    let page = wikitable(&[row("Hull", 1936, &nested)]);
    assert_eq!(ids(&parse(&page)), ["Hull"]);
}

#[test]
fn the_nearest_heading_names_the_section() {
    let page = heading(2, "Chassis")
        + &wikitable(&[row("A", 1936, "–")])
        + &heading(3, "Light Chassis")
        + &wikitable(&[row("B", 1936, "–")])
        + &heading(2, "Upgrades")
        + &wikitable(&[row("C", 1936, "–")]);
    let technologies = parse(&page);
    assert_eq!(find(&technologies, "A").section, "Chassis");
    assert_eq!(find(&technologies, "B").section, "Light Chassis");
    assert_eq!(find(&technologies, "C").section, "Upgrades");
}

#[test]
fn a_section_for_when_a_dlc_is_off_is_skipped() {
    let page = heading(3, "Old way")
        + &community_notice()
        + &dlc_off("La Résistance")
        + &community_notice()
        + &wikitable(&[row("Skipped", 1936, "–")])
        + &heading(3, "Next")
        + &wikitable(&[row("Kept", 1936, "–")]);
    assert_eq!(ids(&parse(&page)), ["Kept"]);
}

#[test]
fn a_section_that_needs_a_dlc_is_read() {
    let page = heading(3, "Armored Cars")
        + &dlc_on("La Résistance")
        + &wikitable(&[row("Armored Car", 1936, "–")]);
    assert_eq!(ids(&parse(&page)), ["Armored_Car"]);
}

#[test]
fn a_notice_only_covers_the_tables_after_it() {
    let page = heading(3, "Computing")
        + &wikitable(&[row("Before", 1936, "–")])
        + &dlc_off("La Résistance")
        + &wikitable(&[row("After", 1936, "–")]);
    assert_eq!(ids(&parse(&page)), ["Before"]);
}

#[test]
fn each_prerequisite_is_a_group_of_its_own() {
    let cell = format!("{}<br>{}", link_to("A"), link_to("B"));
    let page = wikitable(&[
        row("A", 1936, "–"),
        row("B", 1936, "–"),
        row("C", 1937, &cell),
    ]);
    assert_eq!(find(&parse(&page), "C").requires, [["A"], ["B"]]);
}

#[test]
fn one_of_is_a_single_group() {
    let page = wikitable(&[
        row("A", 1936, "–"),
        row("B", 1936, "–"),
        row("C", 1937, &one_of(&["A", "B"])),
    ]);
    assert_eq!(find(&parse(&page), "C").requires, [["A", "B"]]);
}

#[test]
fn a_required_link_beside_a_one_of_list_stays_its_own_group() {
    let cell = format!("{}<br>{}", link_to("A"), one_of(&["B", "D"]));
    let page = wikitable(&[
        row("A", 1936, "–"),
        row("B", 1936, "–"),
        row("D", 1936, "–"),
        row("C", 1937, &cell),
    ]);
    assert_eq!(
        find(&parse(&page), "C").requires,
        [vec!["A"], vec!["B", "D"]]
    );
}

#[test]
fn links_after_excludes_are_exclusions_and_both_sides_carry_them() {
    let flexible = format!("{}{}", link_to("Assembly"), excludes("Streamlined"));
    let page = wikitable(&[
        row("Assembly", 1936, "–"),
        row("Flexible", 1943, &flexible),
        row("Streamlined", 1943, &link_to("Assembly")),
    ]);
    let technologies = parse(&page);
    assert_eq!(find(&technologies, "Flexible").requires, [["Assembly"]]);
    assert_eq!(find(&technologies, "Flexible").excludes, ["Streamlined"]);
    assert_eq!(find(&technologies, "Streamlined").excludes, ["Flexible"]);
}

#[test]
fn who_can_unlock_a_secret_tech_is_not_a_prerequisite() {
    // The focus has the anchor of a technology, as `Jungle Training` really does.
    let unlocks = format!(
        "Can unlock this tech:<ul><li>{}</li></ul>",
        link_on_page("/British_Raj_national_focus_tree", "Jungle_Training")
    );
    let starts = "Starts with this tech: Belgium";
    let page = secret_table(&[
        secret_row("Jungle Training", &unlocks),
        secret_row("Chasseurs Ardennais", starts),
    ]);
    let technologies = parse(&page);
    assert!(find(&technologies, "Jungle_Training").requires.is_empty());
    assert!(
        find(&technologies, "Chasseurs_Ardennais")
            .requires
            .is_empty()
    );
}

#[test]
fn a_secret_tech_has_no_year_and_no_research_time() {
    let technologies = parse(&secret_table(&[secret_row("Hidden", "–")]));
    assert_eq!(technologies[0].year, None);
    assert_eq!(technologies[0].base_days, None);
}

#[test]
fn a_link_to_any_other_page_is_not_a_prerequisite() {
    let cell = link_on_page("/Special_project", "A");
    let page = wikitable(&[row("A", 1936, "–"), row("B", 1937, &cell)]);
    assert!(find(&parse(&page), "B").requires.is_empty());
}

#[test]
fn anchors_are_matched_whatever_their_case() {
    let page = wikitable(&[
        row("Computing Machine", 1938, "–"),
        row("Next", 1939, &link_to("Computing_machine")),
    ]);
    assert_eq!(
        find(&parse(&page), "Next").requires,
        [["Computing_Machine"]]
    );
}

#[test]
fn prerequisites_cross_pages() {
    let naval = wikitable(&[row(
        "Destroyer",
        1936,
        &link_on_page("/Naval_support_technology", "Torpedo"),
    )]);
    let support = wikitable(&[row("Torpedo", 1936, "–")]);
    let technologies = parse_technology_pages(&[
        TechnologyPageSource {
            domain: "Marine",
            markup: &naval,
        },
        TechnologyPageSource {
            domain: "Soutien naval",
            markup: &support,
        },
    ]);
    assert_eq!(find(&technologies, "Destroyer").requires, [["Torpedo"]]);
    assert_eq!(find(&technologies, "Destroyer").domain, "Marine");
    assert_eq!(find(&technologies, "Torpedo").position, 1);
}

#[test]
fn what_the_catalog_cannot_name_stops_being_a_requirement() {
    let page = wikitable(&[
        row("A", 1936, "–"),
        row("B", 1937, &link_to("Nowhere")),
        row("C", 1937, &one_of(&["A", "Nowhere"])),
    ]);
    let technologies = parse(&page);
    assert!(find(&technologies, "B").requires.is_empty());
    assert_eq!(find(&technologies, "C").requires, [["A"]]);
}

#[test]
fn the_anchor_beside_the_name_is_the_id_and_an_older_one_still_resolves() {
    let page = wikitable(&[
        row_with_anchors(
            "Rubber processing",
            &["Synthetic_rubber", "Rubber_processing"],
            1936,
            "–",
        ),
        row("Next", 1937, &link_to("Synthetic_rubber")),
    ]);
    let technologies = parse(&page);
    assert_eq!(technologies[0].id, "Rubber_processing");
    assert_eq!(
        find(&technologies, "Next").requires,
        [["Rubber_processing"]]
    );
}

#[test]
fn an_id_listed_twice_keeps_its_first_row() {
    let page = wikitable(&[row("Twice", 1936, "–"), row("Twice", 1940, "–")]);
    let technologies = parse(&page);
    assert_eq!(technologies.len(), 1);
    assert_eq!(technologies[0].year, Some(1936));
}

#[test]
fn a_sloppy_rowspan_does_not_shift_the_columns() {
    let spanning = "<tr>\n<td><div style=\"font-weight: bold;\">First\
                    <span id=\"First\"></span></div></td>\n<td>1936</td>\n<td>220 days</td>\n\
                    <td>–</td>\n<td rowspan=\"2;\">shared</td></tr>\n";
    let second = "<tr>\n<td><div style=\"font-weight: bold;\">Second\
                  <span id=\"Second\"></span></div></td>\n<td>1937</td>\n<td>110 days</td>\n\
                  <td>–</td></tr>\n";
    let technologies = parse(&table(
        "wikitable",
        &[spanning.to_string(), second.to_string()],
    ));
    assert_eq!(find(&technologies, "Second").year, Some(1937));
    assert_eq!(find(&technologies, "Second").base_days, Some(110));
}

#[test]
fn a_row_with_no_anchor_is_not_a_technology() {
    let page = wikitable(&[
        "<tr><td>Light SP Artillery I</td><td>1936</td><td>220 days</td>\
         <td>–</td><td>x</td></tr>"
            .to_string(),
    ]);
    assert!(parse(&page).is_empty());
}

#[test]
fn positions_follow_the_pages() {
    let page = wikitable(&[row("A", 1936, "–"), row("B", 1936, "–")]);
    let positions: Vec<i64> = parse(&page).iter().map(|t| t.position).collect();
    assert_eq!(positions, [0, 1]);
}

#[test]
fn an_item_a_technology_enables_is_read_with_its_cost_and_picture() {
    let page = wikitable(&[row_with_effects(
        "Infantry Equipment I",
        &["Infantry_Equipment_I"],
        1936,
        "–",
        &item_box("Weapons I", "0.50"),
    )]);
    let equipment = equipment_of(&page);

    let item = &equipment[0];
    assert_eq!(item.id, "Weapons_I");
    assert_eq!(item.name, "Weapons I");
    assert_eq!(item.technology, "Infantry_Equipment_I");
    assert_eq!(item.domain, "Infanterie");
    assert_eq!(item.cost, 0.5);
    assert!(!item.naval);
    assert_eq!(
        item.icon,
        "https://hoi4.paradoxwikis.com/images/0/08/Weapons_I.png"
    );
    assert_eq!(
        item.icon_page,
        "https://hoi4.paradoxwikis.com/File:Weapons_I.png"
    );
}

#[test]
fn units_and_modules_are_not_items() {
    let effects = unit_box("Infantry")
        + &item_box("Super-Heavy Tank Chassis", "50.70")
        + &module_box("Super-Heavy Cannon", "12.50");
    let page = wikitable(&[row_with_effects("Tanks", &["Tanks"], 1936, "–", &effects)]);
    assert_eq!(names(&equipment_of(&page)), ["Super-Heavy Tank Chassis"]);
}

#[test]
fn a_hull_is_built_in_dockyards_and_a_ships_module_is_not_an_item() {
    let effects = hull_box("1936 Destroyer", "500.00") + &battery_box("Heavy Battery II", "1650");
    let page = wikitable(&[row_with_effects(
        "1936 Destroyer",
        &["1936_Destroyer"],
        1936,
        "–",
        &effects,
    )]);
    let equipment = equipment_of(&page);

    assert_eq!(names(&equipment), ["1936 Destroyer"]);
    assert!(equipment[0].naval);
    assert_eq!(equipment[0].cost, 500.0);
}

#[test]
fn an_item_two_technologies_show_belongs_to_the_first() {
    let page = wikitable(&[
        row_with_effects(
            "Artillery",
            &["Artillery"],
            1936,
            "–",
            &item_box("Rocket", "12"),
        ),
        row_with_effects(
            "Rockets",
            &["Rockets"],
            1938,
            "–",
            &item_box("Rocket", "12"),
        ),
    ]);
    let equipment = equipment_of(&page);
    assert_eq!(equipment.len(), 1);
    assert_eq!(equipment[0].technology, "Artillery");
}

#[test]
fn a_section_wanting_a_dlc_off_unlocks_nothing() {
    let page = heading(2, "Tanks")
        + &dlc_off("No Step Back")
        + &wikitable(&[row_with_effects(
            "Light Tank I",
            &["Light_Tank_I"],
            1936,
            "–",
            &item_box("L. Tank I", "8"),
        )])
        + &heading(2, "Chassis")
        + &wikitable(&[row_with_effects(
            "Light Chassis",
            &["Light_Chassis"],
            1936,
            "–",
            &item_box("Light Chassis", "3.2"),
        )]);
    assert_eq!(names(&equipment_of(&page)), ["Light Chassis"]);
}

#[test]
fn an_item_listed_outside_the_tables_belongs_to_the_technology_linking_to_it() {
    let page = heading(2, "Artillery")
        + &wikitable(&[
            row_with_effects(
                "Towed Artillery",
                &["Towed_Artillery"],
                1934,
                "–",
                &link_to_listed("Towed Artillery"),
            ),
            row_with_effects(
                "Inter-War Artillery",
                &["Inter-War_Artillery"],
                1936,
                "–",
                "effects",
            ),
        ])
        + &heading(2, "Equipment")
        + &community_notice()
        + &listed_item_box("Towed Artillery", "3.5")
        + &listed_item_box("Unlinked Gun", "4");
    let equipment = equipment_of(&page);

    assert_eq!(names(&equipment), ["Towed Artillery"]);
    assert_eq!(equipment[0].id, "Towed_Artillery");
    assert_eq!(equipment[0].technology, "Towed_Artillery");
    assert_eq!(equipment[0].cost, 3.5);
}

#[test]
fn a_link_whose_anchor_leads_nowhere_finds_its_item_by_name() {
    let page = wikitable(&[row_with_effects(
        "Advanced Artillery",
        &["Advanced_Artillery"],
        1940,
        "–",
        "<a href=\"#Advanced_Artillery_(Equipment)\">Advanced Artillery</a>",
    )]) + &listed_item_box("Advanced Artillery", "4.5")
        .replace("Advanced_Artillery_(", "Advaced_Artillery_(");
    let equipment = equipment_of(&page);

    assert_eq!(names(&equipment), ["Advanced Artillery"]);
    assert_eq!(equipment[0].technology, "Advanced_Artillery");
}
