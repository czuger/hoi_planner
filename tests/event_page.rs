//! Reading the German event and decision pages.

mod common;

use common::event_markup::{
    cost, event_box, event_trigger, focus_trigger, heading, listed, option,
};
use hoi4_planner::domain::{Catalog, EventKind, GameEvent};
use hoi4_planner::wiki::{EventPageSource, parse_event_pages};

fn focuses() -> Catalog {
    let mut anschluss = common::focus("Anschluss", "Anschluss", "S", 3);
    anschluss.name = "Anschluss".to_string();
    Catalog::new(vec![
        common::focus("Rhineland", "Remilitarize the Rhineland", "S", 0),
        common::focus(
            "Reorganize_the_Wehrmacht",
            "Reorganize the Wehrmacht",
            "S",
            1,
        ),
        common::focus(
            "Heed_von_Neurath's_Concerns",
            "Heed von Neurath's Concerns",
            "S",
            2,
        ),
        anschluss,
    ])
}

fn events_page() -> String {
    heading(2, "id 1 - 20")
        + &event_box(
            Some("germany.4"),
            "Anschluss",
            &(listed("Trigger conditions", &["None".to_string()])
                + &listed("Is triggered only by", &[focus_trigger("Anschluss")])
                + &option("We shall join!")
                + &option("Never!")),
        )
        + &event_box(
            Some("germany.5"),
            "Anschluss Follows",
            &(listed(
                "Is triggered only by",
                &[event_trigger("germany.4", "Anschluss")],
            ) + &option("Fine")),
        )
        + &event_box(
            Some("germany.6"),
            "Either Way",
            &listed(
                "Is triggered only by",
                &[
                    focus_trigger("Rhineland"),
                    event_trigger("germany.4", "Anschluss"),
                ],
            ),
        )
        + &event_box(
            Some("germany.7"),
            "Not Only Focuses",
            &listed(
                "Is triggered only by",
                &[focus_trigger("Rhineland"), "On action".to_string()],
            ),
        )
        + &event_box(
            Some("germany.8"),
            "Another Branch",
            &listed("Is triggered only by", &[focus_trigger("Far_Away")]),
        )
        + &event_box(None, "A Stub", "")
}

fn decisions_page() -> String {
    heading(2, "Reichskommissariat decisions")
        + &event_box(
            Some("GER_norwegen"),
            "Reichskommissariat Norwegen",
            &(cost(25)
                + &listed(
                    "Prerequisites:",
                    &[
                        "Is independent".to_string(),
                        "Norway has <b>not</b> completed the focus Coup".to_string(),
                        "Has completed the focus Heed von Neurath's Concerns or Reorganize the Wehrmacht"
                            .to_string(),
                    ],
                )),
        )
        + &event_box(
            Some("GER_volga"),
            "The Fate of the Volga",
            &(cost(30)
                + &listed(
                    "Prerequisites:",
                    &["Has completed the focus \"The Triumphant Will\" or the Soviet Union does not exist"
                        .to_string()],
                )),
        )
}

fn parse() -> Vec<GameEvent> {
    let events = events_page();
    let decisions = decisions_page();
    parse_event_pages(
        &[
            EventPageSource {
                kind: EventKind::Decision,
                label: "Décisions",
                markup: &decisions,
            },
            EventPageSource {
                kind: EventKind::Event,
                label: "Événements allemands",
                markup: &events,
            },
        ],
        &focuses(),
    )
}

fn entry(id: &str) -> GameEvent {
    parse().into_iter().find(|event| event.id == id).unwrap()
}

#[test]
fn every_box_is_read_in_page_order_under_the_games_id() {
    let ids: Vec<String> = parse().into_iter().map(|event| event.id).collect();
    assert_eq!(
        ids,
        [
            "GER_norwegen",
            "GER_volga",
            "germany.4",
            "germany.5",
            "germany.6",
            "germany.7",
            "germany.8",
            "A_Stub"
        ]
    );
}

#[test]
fn an_event_has_its_options_and_its_page() {
    let anschluss = entry("germany.4");
    assert_eq!(anschluss.kind, EventKind::Event);
    assert_eq!(anschluss.section, "Événements allemands");
    assert_eq!(anschluss.options, ["We shall join!", "Never!"]);
    assert!(entry("A_Stub").options.is_empty());
}

#[test]
fn a_decision_has_its_cost_and_its_category() {
    let norwegen = entry("GER_norwegen");
    assert_eq!(norwegen.kind, EventKind::Decision);
    assert_eq!(norwegen.section, "Reichskommissariat decisions");
    assert_eq!(norwegen.cost, Some(25));
}

#[test]
fn an_event_needs_the_focus_that_fires_it() {
    assert_eq!(entry("germany.4").requires, [["Anschluss"]]);
}

#[test]
fn an_event_fired_by_an_event_needs_what_that_event_needs() {
    assert_eq!(entry("germany.5").requires, [["Anschluss"]]);
}

#[test]
fn an_event_fired_one_way_or_another_needs_one_of_the_focuses() {
    assert_eq!(entry("germany.6").requires, [["Rhineland", "Anschluss"]]);
}

#[test]
fn an_event_that_something_else_can_fire_needs_nothing() {
    assert!(entry("germany.7").requires.is_empty());
}

#[test]
fn a_focus_the_catalog_does_not_carry_is_no_requirement() {
    assert!(entry("germany.8").requires.is_empty());
}

#[test]
fn a_decision_needs_the_focuses_it_names() {
    assert_eq!(
        entry("GER_norwegen").requires,
        [["Heed_von_Neurath's_Concerns", "Reorganize_the_Wehrmacht"]]
    );
}

#[test]
fn a_decision_that_can_do_without_a_focus_needs_none() {
    assert!(entry("GER_volga").requires.is_empty());
}
