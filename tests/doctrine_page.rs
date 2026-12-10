//! Reading the land, naval and air doctrine pages.

mod common;

use common::doctrine_markup::{doctrine_cell, grand_table, heading, starting_table, track_table};
use common::technology_markup::dlc_on;
use hoi4_planner::domain::Doctrine;
use hoi4_planner::wiki::{DoctrinePageSource, parse_doctrine_pages};

fn land_page() -> String {
    heading(2, "Grand Doctrines")
        + &grand_table(&[
            doctrine_cell("Mobile Warfare", &["Planning Speed: +20%"], ""),
            doctrine_cell("Superior Firepower", &["Soft Attack: +10%"], ""),
        ])
        + &heading(2, "Doctrine Tracks")
        + &grand_table(&["<td>a milestone, not a doctrine</td>".to_string()])
        + &heading(2, "Subdoctrines")
        + &heading(3, "Infantry")
        + &track_table(&[
            (
                doctrine_cell("Mobile Infantry", &["Breakthrough: +10%"], ""),
                &["Modernized Cavalry", "Infiltration"],
            ),
            (
                doctrine_cell(
                    "Peoples Militia",
                    &["Available only with: Communism", "Defense: +20%"],
                    &dlc_on("No Compromise, No Surrender"),
                ),
                &["Revolutionary Base Area"],
            ),
        ])
        + &heading(2, "Researching Doctrines")
        + &heading(3, "Starting Doctrines")
        + &starting_table(&[
            ("Mobile Warfare", "German Reich", "Protektorat"),
            ("Superior Firepower", "France", "German Reich"),
        ])
}

fn naval_page() -> String {
    heading(2, "Grand Doctrines")
        + &grand_table(&[doctrine_cell("Trade Interdiction", &[], "")])
        + &heading(2, "Subdoctrines")
        + &heading(3, "Submarines")
        + &track_table(&[(doctrine_cell("Mobile Infantry", &[], ""), &["Wolf"])])
}

fn parse(pages: &[(&str, String)]) -> Vec<Doctrine> {
    let sources: Vec<DoctrinePageSource<'_>> = pages
        .iter()
        .map(|(folder, markup)| DoctrinePageSource { folder, markup })
        .collect();
    parse_doctrine_pages(&sources)
}

fn land() -> Vec<Doctrine> {
    parse(&[("Terre", land_page())])
}

#[test]
fn grand_doctrines_and_subdoctrines_are_read_in_page_order() {
    let names: Vec<String> = land().into_iter().map(|d| d.name).collect();
    assert_eq!(
        names,
        [
            "Mobile Warfare",
            "Superior Firepower",
            "Mobile Infantry",
            "Peoples Militia"
        ]
    );
}

#[test]
fn a_subdoctrine_has_its_track_and_a_grand_doctrine_none() {
    let doctrines = land();
    assert!(doctrines[0].is_grand());
    assert_eq!(doctrines[0].folder, "Terre");
    assert_eq!(doctrines[2].track.as_deref(), Some("Infantry"));
    assert_eq!(doctrines[2].id, "Mobile_Infantry");
}

#[test]
fn a_subdoctrine_has_the_milestones_of_the_row_above_its_own() {
    let doctrines = land();
    assert_eq!(
        doctrines[2].milestones,
        ["Modernized Cavalry", "Infiltration"]
    );
    assert_eq!(doctrines[3].milestones, ["Revolutionary Base Area"]);
    assert!(doctrines[0].milestones.is_empty());
}

#[test]
fn the_icon_is_the_doctrines_own_and_not_a_dlc_notices() {
    let doctrines = land();
    assert!(
        doctrines[3]
            .icon
            .ends_with("/images/8/80/Peoples_Militia.png")
    );
    assert!(
        doctrines[3]
            .icon_page
            .ends_with("/File:Peoples_Militia.png")
    );
}

#[test]
fn an_ideology_is_kept_apart_from_the_effects() {
    let doctrines = land();
    assert_eq!(doctrines[3].restricted_to.as_deref(), Some("Communism"));
    assert_eq!(doctrines[3].effects, ["Defense: +20%"]);
    assert_eq!(doctrines[0].effects, ["Planning Speed: +20%"]);
}

#[test]
fn germanys_starting_doctrines_are_those_of_1936() {
    let doctrines = land();
    assert!(doctrines[0].starting);
    assert!(!doctrines[1].starting);
}

#[test]
fn an_anchor_another_page_already_used_takes_the_folder_in_front() {
    let doctrines = parse(&[("Terre", land_page()), ("Mer", naval_page())]);
    let ids: Vec<&str> = doctrines.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "Mobile_Warfare",
            "Superior_Firepower",
            "Mobile_Infantry",
            "Peoples_Militia",
            "Trade_Interdiction",
            "Mer__Mobile_Infantry"
        ]
    );
    let positions: Vec<i64> = doctrines.iter().map(|d| d.position).collect();
    assert_eq!(positions, [0, 1, 2, 3, 4, 5]);
}

#[test]
fn a_page_with_no_doctrine_gives_none() {
    assert!(parse(&[("Terre", "<p>nothing</p>".to_string())]).is_empty());
}
