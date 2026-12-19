//! Every read and write of the plans, against a database in a temporary folder.

mod common;

use std::collections::BTreeMap;

use hoi4_planner::db::{PlanRecord, Store};
use hoi4_planner::domain::{
    ConstructionProject, DRAFT_PLAN_ID, Design, DesignKind, PlanFields, ProductionLine,
};
use hoi4_planner::error::AppError;
use hoi4_planner::service::{clear_draft, load_draft, save_draft, save_plan};

use common::temp_store::TempStore;

async fn store() -> TempStore {
    TempStore::new().await
}

fn fields(focus_ids: &[&str]) -> PlanFields {
    PlanFields {
        focus_ids: focus_ids.iter().map(ToString::to_string).collect(),
        start_date: Some("1936-01-01".to_string()),
        ..PlanFields::empty()
    }
}

fn marked(focus_ids: &[&str], marks: &[(&str, i64)]) -> PlanFields {
    PlanFields {
        focus_days: marks
            .iter()
            .map(|(id, days)| (id.to_string(), *days))
            .collect(),
        ..fields(focus_ids)
    }
}

async fn saved_ids(store: &Store) -> Vec<String> {
    PlanRecord::list_saved(store)
        .await
        .unwrap()
        .into_iter()
        .map(|plan| plan.id)
        .collect()
}

#[tokio::test]
async fn saving_stores_the_order_under_a_slug() {
    let store = store().await;
    let plan = save_plan(
        &store,
        "Barbarossa rush",
        &fields(&["Rhineland", "Anschluss"]),
    )
    .await
    .unwrap();

    assert_eq!(plan.id, "barbarossa-rush");
    assert_eq!(plan.name, "Barbarossa rush");
    assert_eq!(plan.focus_ids, ["Rhineland", "Anschluss"]);
    assert_eq!(plan.days_per_focus, 35);
}

#[tokio::test]
async fn a_name_is_stored_without_the_spaces_around_it() {
    let plan = save_plan(&*store().await, "  Rush  ", &fields(&[]))
        .await
        .unwrap();
    assert_eq!(plan.name, "Rush");
}

#[tokio::test]
async fn a_plan_with_no_start_date_starts_when_the_game_does() {
    let plan = save_plan(&*store().await, "Rush", &PlanFields::empty())
        .await
        .unwrap();
    assert_eq!(plan.start_date, "1936-01-01");
}

#[tokio::test]
async fn saving_keeps_the_terms_of_the_focuses_it_holds() {
    let plan = marked(&["Rhineland", "Anschluss"], &[("Rhineland", 70)]);
    let stored = save_plan(&*store().await, "Marked", &plan).await.unwrap();
    assert_eq!(
        stored.focus_days,
        BTreeMap::from([("Rhineland".to_string(), 70)])
    );
}

#[tokio::test]
async fn saving_drops_a_term_for_a_focus_not_in_the_order() {
    let plan = marked(&["Rhineland"], &[("Anschluss", 14)]);
    let stored = save_plan(&*store().await, "Marked", &plan).await.unwrap();
    assert!(stored.focus_days.is_empty());
}

#[tokio::test]
async fn saving_the_same_name_revises_one_plan() {
    let store = store().await;
    let first = save_plan(&store, "My plan", &fields(&["Rhineland"]))
        .await
        .unwrap();
    let mut revised = fields(&["Anschluss", "Rhineland"]);
    revised.start_date = Some("1937-01-01".to_string());
    let second = save_plan(&store, "My plan", &revised).await.unwrap();

    assert_eq!(saved_ids(&store).await.len(), 1);
    assert_eq!(second.focus_ids, ["Anschluss", "Rhineland"]);
    assert_eq!(second.start_date, "1937-01-01");
    // An overwrite is the same plan revised, so it keeps its birthday.
    assert_eq!(second.created_at, first.created_at);
    assert!(second.updated_at > first.updated_at);
}

#[tokio::test]
async fn a_name_with_nothing_to_slug_is_refused() {
    let store = store().await;
    let refused = save_plan(&store, "!!!", &fields(&["Rhineland"])).await;
    assert!(matches!(refused, Err(AppError::PlanNameUnusable)));
    assert!(saved_ids(&store).await.is_empty());
}

#[tokio::test]
async fn plans_come_back_most_recently_touched_first() {
    let store = store().await;
    save_plan(&store, "First", &fields(&[])).await.unwrap();
    save_plan(&store, "Second", &fields(&[])).await.unwrap();
    assert_eq!(saved_ids(&store).await, ["second", "first"]);

    save_plan(&store, "First", &fields(&[])).await.unwrap();
    assert_eq!(saved_ids(&store).await, ["first", "second"]);
}

#[tokio::test]
async fn find_gets_a_plan_by_its_slug_or_nothing() {
    let store = store().await;
    save_plan(&store, "Barbarossa rush", &fields(&["Anschluss"]))
        .await
        .unwrap();

    let found = PlanRecord::find(&store, "barbarossa-rush")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(found.focus_ids, ["Anschluss"]);
    assert!(PlanRecord::find(&store, "nope").await.unwrap().is_none());
}

#[tokio::test]
async fn delete_says_whether_there_was_one() {
    let store = store().await;
    save_plan(&store, "Doomed", &fields(&[])).await.unwrap();

    assert!(PlanRecord::delete(&store, "doomed").await.unwrap());
    assert!(!PlanRecord::delete(&store, "doomed").await.unwrap());
    assert!(saved_ids(&store).await.is_empty());
}

#[tokio::test]
async fn a_plan_may_hold_a_focus_the_catalog_lost() {
    // Nothing joins the two tables: a re-import must not fail a save.
    let plan = save_plan(&*store().await, "Stale", &fields(&["gone_focus"]))
        .await
        .unwrap();
    assert_eq!(plan.focus_ids, ["gone_focus"]);
}

#[tokio::test]
async fn the_draft_is_stored_without_a_name_to_slug() {
    let store = store().await;
    let draft = save_draft(&store, "", &fields(&["Rhineland"]))
        .await
        .unwrap();

    assert_eq!(draft.id, DRAFT_PLAN_ID);
    assert_eq!(
        load_draft(&store).await.unwrap().unwrap().focus_ids,
        ["Rhineland"]
    );
}

#[tokio::test]
async fn the_draft_is_one_plan_however_often_it_is_written() {
    let store = store().await;
    let first = save_draft(&store, "", &fields(&["Rhineland"]))
        .await
        .unwrap();
    let second = save_draft(&store, "Half named", &fields(&["Rhineland", "Anschluss"]))
        .await
        .unwrap();

    assert_eq!(second.focus_ids, ["Rhineland", "Anschluss"]);
    assert_eq!(second.name, "Half named");
    assert_eq!(second.created_at, first.created_at);
    assert_eq!(load_draft(&store).await.unwrap(), Some(second));
    assert!(saved_ids(&store).await.is_empty());
}

#[tokio::test]
async fn the_draft_keeps_the_terms_of_the_focuses_it_holds() {
    let plan = marked(&["Rhineland"], &[("Rhineland", 70), ("Gone", 14)]);
    let draft = save_draft(&*store().await, "", &plan).await.unwrap();
    assert_eq!(
        draft.focus_days,
        BTreeMap::from([("Rhineland".to_string(), 70)])
    );
}

#[tokio::test]
async fn the_draft_is_not_offered_among_the_saved_plans() {
    let store = store().await;
    save_plan(&store, "Barbarossa rush", &fields(&["Anschluss"]))
        .await
        .unwrap();
    save_draft(&store, "", &fields(&["Rhineland"]))
        .await
        .unwrap();
    assert_eq!(saved_ids(&store).await, ["barbarossa-rush"]);
}

#[tokio::test]
async fn a_plan_named_draft_is_not_the_draft() {
    let store = store().await;
    save_draft(&store, "", &fields(&["Rhineland"]))
        .await
        .unwrap();
    save_plan(&store, "Draft", &fields(&["Anschluss"]))
        .await
        .unwrap();

    assert_eq!(
        load_draft(&store).await.unwrap().unwrap().focus_ids,
        ["Rhineland"]
    );
    let plan = PlanRecord::find(&store, "draft").await.unwrap().unwrap();
    assert_eq!(plan.focus_ids, ["Anschluss"]);
}

#[tokio::test]
async fn there_is_no_draft_before_anything_is_built() {
    assert!(load_draft(&*store().await).await.unwrap().is_none());
}

#[tokio::test]
async fn clearing_the_draft_says_whether_there_was_one() {
    let store = store().await;
    save_draft(&store, "", &fields(&["Rhineland"]))
        .await
        .unwrap();

    assert!(clear_draft(&store).await.unwrap());
    assert!(!clear_draft(&store).await.unwrap());
    assert!(load_draft(&store).await.unwrap().is_none());
}

#[tokio::test]
async fn clearing_the_draft_leaves_the_saved_plans_alone() {
    let store = store().await;
    save_plan(&store, "Barbarossa rush", &fields(&["Anschluss"]))
        .await
        .unwrap();
    save_draft(&store, "", &fields(&["Rhineland"]))
        .await
        .unwrap();

    clear_draft(&store).await.unwrap();
    assert_eq!(saved_ids(&store).await, ["barbarossa-rush"]);
}

#[tokio::test]
async fn a_database_file_keeps_what_it_holds_and_gets_its_folders_made() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("deep/down/plans.db");

    let store = Store::open(&path).await.unwrap();
    let kept = save_plan(
        &store,
        "Kept",
        &marked(&["Anschluss"], &[("Anschluss", 70)]),
    )
    .await
    .unwrap();
    store.close().await;

    let reopened = Store::open(&path).await.unwrap();
    assert_eq!(
        PlanRecord::find(&reopened, "kept").await.unwrap(),
        Some(kept)
    );
    reopened.close().await;
}

#[tokio::test]
async fn a_closed_database_fails_as_a_database_error() {
    let store = store().await;
    store.close().await;

    let error = save_plan(&store, "Rush", &fields(&[])).await.unwrap_err();
    assert!(error.is_database());
    assert!(store.ping().await.is_err());
}

fn by_focus(attached: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    attached
        .iter()
        .map(|(focus_id, ids)| {
            let ids = ids.iter().map(ToString::to_string).collect();
            (focus_id.to_string(), ids)
        })
        .collect()
}

fn attached(focus_ids: &[&str], attached: &[(&str, &[&str])]) -> PlanFields {
    PlanFields {
        focus_technologies: by_focus(attached),
        ..fields(focus_ids)
    }
}

fn hired(focus_ids: &[&str], hired: &[(&str, &[&str])]) -> PlanFields {
    PlanFields {
        focus_staff: by_focus(hired),
        ..fields(focus_ids)
    }
}

fn commented(focus_ids: &[&str], comments: &[(&str, &[&str])]) -> PlanFields {
    PlanFields {
        focus_comments: by_focus(comments),
        ..fields(focus_ids)
    }
}

#[tokio::test]
async fn a_plan_keeps_its_comments_by_focus_in_their_order() {
    let store = store().await;
    let plan = commented(&["A"], &[("A", &["puis l'Autriche", "garder 2 PP"])]);
    save_plan(&store, "Rush", &plan).await.unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(
        stored.focus_comments["A"],
        ["puis l'Autriche", "garder 2 PP"]
    );
}

#[tokio::test]
async fn comments_of_a_focus_not_in_the_order_are_not_stored() {
    let store = store().await;
    let plan = commented(&["A"], &[("A", &["note"]), ("Gone", &["lost"]), ("B", &[])]);
    let stored = save_draft(&store, "", &plan).await.unwrap();

    assert_eq!(stored.focus_comments.len(), 1);
    assert_eq!(stored.focus_comments["A"], ["note"]);
}

#[tokio::test]
async fn a_plan_keeps_its_technologies_in_their_order() {
    let store = store().await;
    let plan = attached(&["A"], &[("A", &["T2", "T1"])]);
    save_plan(&store, "Rush", &plan).await.unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(stored.focus_technologies["A"], ["T2", "T1"]);
}

#[tokio::test]
async fn technologies_of_a_focus_not_in_the_order_are_not_stored() {
    let store = store().await;
    let plan = attached(&["A"], &[("A", &["T1"]), ("Gone", &["T2"]), ("B", &[])]);
    let stored = save_draft(&store, "", &plan).await.unwrap();

    assert_eq!(stored.focus_technologies.len(), 1);
    assert_eq!(stored.focus_technologies["A"], ["T1"]);
}

#[tokio::test]
async fn a_plan_keeps_its_staff_by_focus_in_their_order() {
    let store = store().await;
    let plan = hired(&["A"], &[("A", &["Krupp", "Heinz_Guderian__Theorists"])]);
    save_plan(&store, "Rush", &plan).await.unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(
        stored.focus_staff["A"],
        ["Krupp", "Heinz_Guderian__Theorists"]
    );
}

#[tokio::test]
async fn staff_of_a_focus_not_in_the_order_are_not_stored() {
    let store = store().await;
    let plan = hired(
        &["A"],
        &[("A", &["Krupp"]), ("Gone", &["Franz_Halder"]), ("B", &[])],
    );
    let stored = save_draft(&store, "", &plan).await.unwrap();

    assert_eq!(stored.focus_staff.len(), 1);
    assert_eq!(stored.focus_staff["A"], ["Krupp"]);
}

fn tagged(tags: &[(&str, &str)]) -> PlanFields {
    PlanFields {
        focus_technologies: by_focus(&[("A", &["T1", "T2"]), ("Gone", &["T3"])]),
        technology_designers: tags
            .iter()
            .map(|(technology, designer)| (technology.to_string(), designer.to_string()))
            .collect(),
        ..fields(&["A", "B"])
    }
}

#[tokio::test]
async fn a_plan_keeps_the_designer_of_each_technology() {
    let store = store().await;
    save_plan(
        &store,
        "Rush",
        &tagged(&[("T1", "Porsche"), ("T2", "Porsche")]),
    )
    .await
    .unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(stored.technology_designers.len(), 2);
    assert_eq!(stored.technology_designers["T1"], "Porsche");
}

#[tokio::test]
async fn a_tag_goes_with_its_technology_and_needs_no_designer_hired() {
    let store = store().await;
    let plan = tagged(&[
        ("T1", "Porsche"),
        ("T2", "Henschel"),
        ("T3", "Porsche"),
        ("Nowhere", "Porsche"),
    ]);
    let stored = save_draft(&store, "", &plan).await.unwrap();

    assert_eq!(
        stored.technology_designers,
        BTreeMap::from([
            ("T1".to_string(), "Porsche".to_string()),
            ("T2".to_string(), "Henschel".to_string()),
        ])
    );
}

#[tokio::test]
async fn ids_holding_dots_and_dollars_are_stored_as_they_are() {
    let store = store().await;
    let plan = PlanFields {
        focus_staff: by_focus(&[("W.A", &["W._von_Richthofen"])]),
        focus_comments: by_focus(&[("$B", &["a.b $c"])]),
        ..marked(&["W.A", "$B"], &[("W.A", 14)])
    };
    save_plan(&store, "Rush", &plan).await.unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(stored.focus_days["W.A"], 14);
    assert_eq!(stored.focus_staff["W.A"], ["W._von_Richthofen"]);
    assert_eq!(stored.focus_comments["$B"], ["a.b $c"]);
}

fn line(id: &str, equipment: &str, factories: i64, designer: Option<&str>) -> ProductionLine {
    ProductionLine {
        line: id.to_string(),
        equipment: equipment.to_string(),
        factories,
        designer: designer.map(ToString::to_string),
    }
}

fn producing(focus_ids: &[&str], lines: &[(&str, Vec<ProductionLine>)]) -> PlanFields {
    PlanFields {
        focus_production: lines
            .iter()
            .map(|(focus_id, lines)| (focus_id.to_string(), lines.clone()))
            .collect(),
        ..fields(focus_ids)
    }
}

#[tokio::test]
async fn a_plan_keeps_its_production_lines_in_their_order() {
    let store = store().await;
    let lines = vec![
        line("l1", "Weapons_I", 10, Some("Rheinmetall")),
        line("l2", "Basic_Eq.", 2, None),
    ];
    let plan = producing(&["A"], &[("A", lines.clone())]);
    save_plan(&store, "Rush", &plan).await.unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(stored.focus_production["A"], lines);
}

#[tokio::test]
async fn production_of_a_focus_not_in_the_order_is_not_stored() {
    let store = store().await;
    let plan = producing(
        &["A"],
        &[
            ("A", vec![line("l1", "Truck", 3, None)]),
            ("Gone", vec![line("l2", "Truck", 1, None)]),
            ("B", Vec::new()),
        ],
    );
    let stored = save_draft(&store, "", &plan).await.unwrap();

    assert_eq!(stored.focus_production.len(), 1);
    assert_eq!(stored.focus_production["A"], [line("l1", "Truck", 3, None)]);
}

#[tokio::test]
async fn a_line_stored_with_no_id_reads_back_numbered() {
    let store = store().await;
    let plan = producing(
        &["A", "B"],
        &[
            ("A", vec![line("", "Truck", 3, None)]),
            (
                "B",
                vec![line("l1", "Truck", 0, None), line("", "Truck", 2, None)],
            ),
        ],
    );
    let stored = save_draft(&store, "", &plan).await.unwrap();

    assert_eq!(stored.focus_production["A"][0].line, "l2");
    assert_eq!(stored.focus_production["B"][0].line, "l1");
    assert_eq!(stored.focus_production["B"][1].line, "l3");
}

#[tokio::test]
async fn a_plan_keeps_its_doctrines_events_and_options_and_drops_what_has_no_focus() {
    let store = store().await;
    let plan = PlanFields {
        focus_doctrines: by_focus(&[("A", &["Wolfpacks", "Mobile_Warfare"]), ("Gone", &["X"])]),
        focus_events: by_focus(&[
            ("A", &["germany.4"]),
            ("B", &["GER.norwegen"]),
            ("Gone", &["germany.5"]),
        ]),
        event_options: BTreeMap::from([
            ("germany.4".to_string(), 1),
            ("germany.5".to_string(), 0),
            ("Nowhere".to_string(), 2),
        ]),
        ..fields(&["A", "B"])
    };
    save_plan(&store, "Rush", &plan).await.unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(
        stored.focus_doctrines,
        by_focus(&[("A", &["Wolfpacks", "Mobile_Warfare"])])
    );
    assert_eq!(
        stored.focus_events,
        by_focus(&[("A", &["germany.4"]), ("B", &["GER.norwegen"])])
    );
    assert_eq!(
        stored.event_options,
        BTreeMap::from([("germany.4".to_string(), 1)])
    );
}

fn project(id: &str, building: &str, state: &str, factories: i64) -> ConstructionProject {
    ConstructionProject {
        project: id.to_string(),
        building: building.to_string(),
        state: state.to_string(),
        levels: 2,
        factories,
    }
}

#[tokio::test]
async fn a_plan_keeps_its_construction_and_drops_what_has_no_focus() {
    let store = store().await;
    let projects = vec![
        project("c1", "Civilian_factory", "51", 15),
        project("c2", "Infrastructure", "5", 0),
    ];
    let plan = PlanFields {
        focus_construction: BTreeMap::from([
            ("A".to_string(), projects.clone()),
            ("Gone".to_string(), vec![project("c3", "Air_base", "5", 5)]),
            ("B".to_string(), Vec::new()),
        ]),
        ..fields(&["A", "B"])
    };
    save_plan(&store, "Rush", &plan).await.unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(stored.focus_construction.len(), 1);
    assert_eq!(stored.focus_construction["A"], projects);
}

#[tokio::test]
async fn a_plan_keeps_its_tank_designs_and_drops_what_has_no_focus() {
    let store = store().await;
    let design = |id: &str| Design {
        design: id.to_string(),
        kind: DesignKind::Tank,
        name: "Panzer III".to_string(),
        chassis: "Basic_Medium_Tank_Chassis".to_string(),
        modules: BTreeMap::from([("engine".to_string(), "Gasoline_Engine".to_string())]),
        engine_level: 2,
        armor_level: 1,
    };
    let plan = PlanFields {
        focus_designs: BTreeMap::from([
            ("A".to_string(), vec![design("t1")]),
            ("Gone".to_string(), vec![design("t2")]),
        ]),
        ..fields(&["A"])
    };
    save_plan(&store, "Rush", &plan).await.unwrap();

    let stored = PlanRecord::find(&store, "rush").await.unwrap().unwrap();
    assert_eq!(stored.focus_designs.len(), 1);
    assert_eq!(stored.focus_designs["A"], vec![design("t1")]);
}
