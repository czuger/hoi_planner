//! A plan as a file: the download, and what an import hands back.

mod common;

use axum::http::StatusCode;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use common::app::{Answer, TestApp};
use hoi4_planner::db::PlanRecord;
use hoi4_planner::domain::{ConstructionProject, FILE_FORMAT, PlanFields, VERSION};
use hoi4_planner::service::{load_draft, save_plan};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn a_file() -> Value {
    json!({
        "format": FILE_FORMAT,
        "version": VERSION,
        "name": "Barbarossa rush",
        "focus_ids": ["Rhineland", "Anschluss"],
        "start_date": "1936-01-01",
        "days_per_focus": 35,
        "focus_days": {"Anschluss": 70},
    })
}

/// The panel, exported: what the Export button posts.
async fn export(app: &TestApp, extra: Value) -> Answer {
    let mut body = json!({"name": "Barbarossa rush", "focus_ids": ["Rhineland"]});
    if let Value::Object(extra) = extra {
        for (key, value) in extra {
            body[key] = value;
        }
    }
    app.post("/api/plans/export", body).await
}

fn disposition(answer: &Answer) -> String {
    answer.headers[CONTENT_DISPOSITION]
        .to_str()
        .unwrap()
        .to_string()
}

async fn save(app: &TestApp, fields: PlanFields) {
    save_plan(&app.store, "Barbarossa rush", &fields)
        .await
        .unwrap();
}

#[tokio::test]
async fn exporting_the_panel_gives_a_plan_file() {
    let app = TestApp::with_catalog().await;
    let answer = export(&app, json!({"focus_ids": ["Rhineland", "Anschluss"]})).await;

    assert_eq!(answer.json()["format"], FILE_FORMAT);
    assert_eq!(
        answer.json()["focus_ids"],
        json!(["Rhineland", "Anschluss"])
    );
    assert!(disposition(&answer).contains("attachment"));
}

#[tokio::test]
async fn the_file_is_indented_keeps_its_accents_and_ends_with_a_new_line() {
    let app = TestApp::with_catalog().await;
    let answer = export(&app, json!({"name": "Plan à Zürich"})).await;

    assert!(answer.body.starts_with(&format!(
        "{{\n  \"format\": \"hoi4-planner-plan\",\n  \"version\": {VERSION},\n  \"name\": \"Plan à Zürich\","
    )));
    assert!(answer.body.ends_with("}\n"));
}

#[tokio::test]
async fn exporting_twice_gives_the_same_bytes() {
    let app = TestApp::with_catalog().await;
    let first = export(
        &app,
        json!({"focus_days": {"Rhineland": 70, "Anschluss": 14}}),
    )
    .await;
    let second = export(
        &app,
        json!({"focus_days": {"Anschluss": 14, "Rhineland": 70}}),
    )
    .await;
    assert_eq!(first.body, second.body);
}

#[tokio::test]
async fn the_download_is_named_after_the_plan() {
    let app = TestApp::new().await;
    let answer = export(&app, json!({"name": "Barbarossa rush"})).await;
    assert!(disposition(&answer).contains("filename=\"barbarossa-rush.hoi4plan.json\""));
}

#[tokio::test]
async fn a_plan_with_no_usable_name_still_downloads() {
    let app = TestApp::new().await;
    let answer = export(&app, json!({"name": ""})).await;
    assert!(disposition(&answer).contains("filename=\"plan.hoi4plan.json\""));
}

#[tokio::test]
async fn the_exported_file_names_and_dates_the_focuses() {
    let app = TestApp::with_catalog().await;
    let answer = export(&app, json!({"focus_ids": ["Rhineland"]})).await;
    assert_eq!(
        answer.json()["focuses"],
        json!([{
            "position": 1,
            "id": "Rhineland",
            "name": "Remilitarize the Rhineland",
            "days": 35,
            "completes_on": "1936-02-05",
        }])
    );
}

#[tokio::test]
async fn the_panel_is_checked_the_way_a_save_is() {
    let app = TestApp::new().await;
    let days = export(&app, json!({"days_per_focus": 0})).await;
    assert_eq!(days.status, StatusCode::BAD_REQUEST);
    let ids = export(&app, json!({"focus_ids": "Rhineland"})).await;
    assert_eq!(ids.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_saved_plan_exports_by_id() {
    let app = TestApp::with_catalog().await;
    save(
        &app,
        PlanFields {
            focus_ids: vec!["Rhineland".to_string()],
            start_date: Some("1936-01-01".to_string()),
            focus_days: BTreeMap::from([("Rhineland".to_string(), 14)]),
            ..PlanFields::empty()
        },
    )
    .await;

    let answer = app.get("/api/plans/barbarossa-rush/export").await;
    assert_eq!(answer.json()["name"], "Barbarossa rush");
    assert_eq!(answer.json()["focus_days"], json!({"Rhineland": 14}));
    assert!(disposition(&answer).contains("filename=\"barbarossa-rush.hoi4plan.json\""));
}

#[tokio::test]
async fn exporting_a_plan_that_is_not_there() {
    let app = TestApp::new().await;
    let answer = app.get("/api/plans/nope/export").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_panel_reads_as_text_to_copy() {
    let app = TestApp::with_technologies().await;
    let mut panel = json!({
        "name": "Barbarossa rush",
        "focus_ids": ["Rhineland", "Anschluss"],
        "focus_days": {"Anschluss": 70},
        "focus_technologies": {"Rhineland": ["Construction_I"]},
        "focus_comments": {"Anschluss": ["puis la Tchécoslovaquie"]},
    });
    panel["start_date"] = json!("1936-01-01");
    let answer = app.post("/api/plans/export/text", panel).await;

    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.headers[CONTENT_TYPE], "text/plain; charset=utf-8");
    assert!(answer.headers.get(CONTENT_DISPOSITION).is_none());
    assert_eq!(
        answer.body,
        "Barbarossa rush — début 1 janv. 1936\n\n\
         1. 5 févr. 1936 — Remilitarize the Rhineland\n   \
         Technologies : Construction I\n\
         2. 15 avr. 1936 — Anschluss (70 j)\n   \
         Commentaires : puis la Tchécoslovaquie\n"
    );
}

#[tokio::test]
async fn the_text_is_checked_the_way_a_save_is() {
    let app = TestApp::new().await;
    let answer = app
        .post("/api/plans/export/text", json!({"days_per_focus": 0}))
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(answer.json()["error"].is_string());
}

#[tokio::test]
async fn a_saved_plan_reads_as_text_by_id() {
    let app = TestApp::with_catalog().await;
    save(
        &app,
        PlanFields {
            focus_ids: vec!["Rhineland".to_string()],
            start_date: Some("1937-06-01".to_string()),
            ..PlanFields::empty()
        },
    )
    .await;

    let answer = app.get("/api/plans/barbarossa-rush/export/text").await;
    assert_eq!(
        answer.body,
        "Barbarossa rush — début 1 juin 1937\n\n1. 6 juil. 1937 — Remilitarize the Rhineland\n"
    );
    let missing = app.get("/api/plans/nope/export/text").await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_plan_survives_the_round_trip() {
    let app = TestApp::with_catalog().await;
    save(
        &app,
        PlanFields {
            focus_ids: vec!["Rhineland".to_string(), "Anschluss".to_string()],
            start_date: Some("1937-06-01".to_string()),
            days_per_focus: 20,
            focus_days: BTreeMap::from([("Anschluss".to_string(), 70)]),
            focus_technologies: BTreeMap::from([(
                "Anschluss".to_string(),
                vec!["Construction_I".to_string()],
            )]),
            focus_staff: BTreeMap::from([("Rhineland".to_string(), vec!["Krupp".to_string()])]),
            focus_comments: BTreeMap::from([(
                "Anschluss".to_string(),
                vec!["avant la Tchécoslovaquie".to_string()],
            )]),
            focus_doctrines: BTreeMap::from([(
                "Rhineland".to_string(),
                vec!["Wolfpacks".to_string()],
            )]),
            focus_events: BTreeMap::from([(
                "Anschluss".to_string(),
                vec!["germany.4".to_string()],
            )]),
            event_options: BTreeMap::from([("germany.4".to_string(), 1)]),
            focus_construction: BTreeMap::from([(
                "Rhineland".to_string(),
                vec![ConstructionProject {
                    project: "c1".to_string(),
                    building: "Civilian_factory".to_string(),
                    state: "50".to_string(),
                    levels: 2,
                    factories: 15,
                }],
            )]),
            ..PlanFields::empty()
        },
    )
    .await;
    let file = app.get("/api/plans/barbarossa-rush/export").await.json();

    let answer = app.post("/api/plans/import", file).await;
    assert_eq!(
        answer.json()["plan"],
        json!({
            "name": "Barbarossa rush",
            "focus_ids": ["Rhineland", "Anschluss"],
            "start_date": "1937-06-01",
            "days_per_focus": 20,
            "focus_days": {"Anschluss": 70},
            "focus_technologies": {"Anschluss": ["Construction_I"]},
            "focus_staff": {"Rhineland": ["Krupp"]},
            "focus_comments": {"Anschluss": ["avant la Tchécoslovaquie"]},
            "technology_designers": {},
            "focus_production": {},
            "focus_construction": {"Rhineland": [
                {"project": "c1", "building": "Civilian_factory", "state": "50",
                 "levels": 2, "factories": 15},
            ]},
            "focus_designs": {},
            "focus_doctrines": {"Rhineland": ["Wolfpacks"]},
            "focus_events": {"Anschluss": ["germany.4"]},
            "event_options": {"germany.4": 1},
        })
    );
}

#[tokio::test]
async fn the_file_carries_the_comments_on_their_lines() {
    let app = TestApp::with_catalog().await;
    let panel = json!({
        "name": "Rush",
        "focus_ids": ["Rhineland"],
        "focus_comments": {"Rhineland": ["garder 2 PP", "puis l'Autriche"]},
    });
    let file = app.post("/api/plans/export", panel).await.json();

    assert_eq!(file["version"], VERSION);
    assert_eq!(
        file["focus_comments"],
        json!({"Rhineland": ["garder 2 PP", "puis l'Autriche"]})
    );
    assert_eq!(
        file["focuses"][0]["comments"],
        json!(["garder 2 PP", "puis l'Autriche"])
    );
}

#[tokio::test]
async fn importing_stores_nothing() {
    let app = TestApp::with_catalog().await;
    app.post("/api/plans/import", a_file()).await;

    assert!(PlanRecord::list_saved(&app.store).await.unwrap().is_empty());
    assert!(load_draft(&app.store).await.unwrap().is_none());
}

#[tokio::test]
async fn importing_says_which_focuses_this_catalog_has_lost() {
    let app = TestApp::with_catalog().await;
    let mut file = a_file();
    file["focus_ids"] = json!(["Rhineland", "Sea_Lion"]);

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["unknown"], json!(["Sea_Lion"]));
    // Kept all the same: the plan is the order, and it is not ours to shorten.
    assert_eq!(body["plan"]["focus_ids"], json!(["Rhineland", "Sea_Lion"]));
}

#[tokio::test]
async fn a_file_that_is_not_one_of_ours_is_refused() {
    let app = TestApp::with_catalog().await;
    let answer = app
        .post("/api/plans/import", json!({"focus_ids": ["Rhineland"]}))
        .await;

    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(
        answer.json()["error"]
            .as_str()
            .unwrap()
            .contains(FILE_FORMAT)
    );
}

#[tokio::test]
async fn an_imported_file_is_checked_the_way_a_save_is() {
    let app = TestApp::with_catalog().await;
    let mut negative = a_file();
    negative["focus_days"] = json!({"Rhineland": -1});
    let answer = app.post("/api/plans/import", negative).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);

    let mut not_ids = a_file();
    not_ids["focus_ids"] = json!([7]);
    let answer = app.post("/api/plans/import", not_ids).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_file_exported_by_the_python_planner_still_imports() {
    let app = TestApp::with_catalog().await;
    let file = json!({
        "format": "hoi4-planner-plan",
        "version": 1,
        "name": "Ancien plan",
        "focus_ids": ["Rhineland"],
        "start_date": "1936-01-01",
        "days_per_focus": 35,
        "focus_days": {},
        "focuses": [{"position": 1, "id": "Rhineland", "name": "x", "days": 35, "completes_on": "1936-02-05"}],
    });
    let answer = app.post("/api/plans/import", file).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.json()["plan"]["name"], "Ancien plan");
    assert_eq!(answer.json()["unknown"], json!([]));
}

#[tokio::test]
async fn the_file_carries_the_technologies_and_names_them_beside_their_focus() {
    let app = TestApp::with_technologies().await;
    let answer = export(
        &app,
        json!({"focus_technologies": {"Rhineland": ["Construction_I", "Gone"]}}),
    )
    .await;

    let file = answer.json();
    assert_eq!(
        file["focus_technologies"],
        json!({"Rhineland": ["Construction_I", "Gone"]})
    );
    assert_eq!(
        file["focuses"][0]["technologies"],
        json!([{"id": "Construction_I", "name": "Construction I"}])
    );
}

#[tokio::test]
async fn a_focus_with_no_technology_has_no_empty_list_in_the_echo() {
    let app = TestApp::with_technologies().await;
    let file = export(&app, json!({})).await.json();
    assert!(file["focuses"][0].get("technologies").is_none());
}

#[tokio::test]
async fn exporting_technologies_twice_gives_the_same_bytes() {
    let app = TestApp::with_technologies().await;
    let extra = json!({"focus_technologies": {"Rhineland": ["Construction_II", "Construction_I"]}});
    let first = export(&app, extra.clone()).await;
    let second = export(&app, extra).await;
    assert_eq!(first.body, second.body);
}

#[tokio::test]
async fn a_saved_plan_exports_with_its_technologies() {
    let app = TestApp::with_technologies().await;
    let mut fields = PlanFields::empty();
    fields.focus_ids = vec!["Rhineland".to_string()];
    fields.focus_technologies =
        BTreeMap::from([("Rhineland".to_string(), vec!["Construction_I".to_string()])]);
    save(&app, fields).await;

    let file = app.get("/api/plans/barbarossa-rush/export").await.json();
    assert_eq!(
        file["focus_technologies"],
        json!({"Rhineland": ["Construction_I"]})
    );
}

#[tokio::test]
async fn an_import_hands_the_technologies_back_and_says_which_are_unknown() {
    let app = TestApp::with_technologies().await;
    let mut file = a_file();
    file["focus_technologies"] = json!({"Rhineland": ["Construction_I", "Gone"]});

    let answer = app.post("/api/plans/import", file).await.json();
    assert_eq!(
        answer["plan"]["focus_technologies"],
        json!({"Rhineland": ["Construction_I", "Gone"]})
    );
    assert_eq!(answer["unknown_technologies"], json!(["Gone"]));
}

#[tokio::test]
async fn a_file_from_before_technologies_imports_with_none() {
    let app = TestApp::with_technologies().await;
    let mut file = a_file();
    file["version"] = json!(1);

    let answer = app.post("/api/plans/import", file).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.json()["plan"]["focus_technologies"], json!({}));
    assert_eq!(answer.json()["unknown_technologies"], json!([]));
}

#[tokio::test]
async fn the_file_carries_the_staff_and_names_their_posts() {
    let app = TestApp::with_staff().await;
    let file = export(
        &app,
        json!({
            "focus_ids": ["Rhineland"],
            "focus_staff": {"Rhineland": ["Gone", "Heinz_Guderian__Theorists"]},
        }),
    )
    .await
    .json();

    assert_eq!(
        file["focus_staff"],
        json!({"Rhineland": ["Gone", "Heinz_Guderian__Theorists"]})
    );
    assert_eq!(
        file["focuses"][0]["staff"],
        json!([{"id": "Heinz_Guderian__Theorists", "name": "Heinz Guderian", "post": "Theorists"}])
    );
}

#[tokio::test]
async fn the_file_carries_each_technologys_designer() {
    let app = TestApp::with_staff().await;
    let panel = json!({
        "focus_ids": ["Rhineland"],
        "focus_technologies": {"Rhineland": ["Construction_I"]},
        "focus_staff": {"Rhineland": ["Porsche"]},
        "technology_designers": {"Construction_I": "Porsche"},
    });
    let file = export(&app, panel).await.json();
    assert_eq!(
        file["technology_designers"],
        json!({"Construction_I": "Porsche"})
    );

    let answer = app.post("/api/plans/import", file).await.json();
    assert_eq!(
        answer["plan"]["technology_designers"],
        json!({"Construction_I": "Porsche"})
    );
}

#[tokio::test]
async fn importing_says_which_staff_this_catalog_has_lost() {
    let app = TestApp::with_staff().await;
    let mut file = a_file();
    file["focus_staff"] = json!({"Rhineland": ["Krupp", "Gone"]});

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["unknown_staff"], json!(["Gone"]));
    assert_eq!(
        body["plan"]["focus_staff"],
        json!({"Rhineland": ["Krupp", "Gone"]})
    );
}

#[tokio::test]
async fn the_file_carries_the_production_lines_and_names_them() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "focus_ids": ["Rhineland"],
        "focus_production": {"Rhineland": [
            {"line": "l1", "equipment": "Weapons_I", "factories": 10, "designer": "Porsche"},
            {"line": "l2", "equipment": "1936_Destroyer", "factories": "3"},
        ]},
    });
    let file = export(&app, panel).await.json();
    assert_eq!(
        file["focus_production"],
        json!({"Rhineland": [
            {"line": "l1", "equipment": "Weapons_I", "factories": 10, "designer": "Porsche"},
            {"line": "l2", "equipment": "1936_Destroyer", "factories": 3},
        ]})
    );
    assert_eq!(
        file["focuses"][0]["production"],
        json!([
            {"line": "l1", "change": "new", "id": "Weapons_I", "name": "Weapons I",
             "factories": 10, "designer": "Porsche"},
            {"line": "l2", "change": "new", "id": "1936_Destroyer", "name": "1936 Destroyer",
             "factories": 3, "naval": true},
        ])
    );

    let answer = app.post("/api/plans/import", file).await.json();
    assert_eq!(
        answer["plan"]["focus_production"]["Rhineland"][0],
        json!({"line": "l1", "equipment": "Weapons_I", "factories": 10, "designer": "Porsche"})
    );
    assert_eq!(answer["unknown_equipment"], json!([]));
}

#[tokio::test]
async fn importing_says_which_items_this_catalog_has_lost() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["focus_production"] = json!({"Rhineland": [
        {"equipment": "Weapons_I", "factories": 2},
        {"equipment": "Gone", "factories": 1},
    ]});

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["unknown_equipment"], json!(["Gone"]));
    assert_eq!(
        body["plan"]["focus_production"]["Rhineland"][1],
        json!({"line": "l2", "equipment": "Gone", "factories": 1})
    );
}

#[tokio::test]
async fn the_file_echoes_what_each_focus_builds_and_where() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "name": "Rush",
        "focus_ids": ["Rhineland", "Anschluss"],
        "focus_construction": {
            "Rhineland": [{"project": "c1", "building": "Civilian_factory", "state": "50",
                           "levels": 3, "factories": 15}],
            "Anschluss": [{"project": "c1", "building": "Civilian_factory", "state": "51",
                           "levels": 3, "factories": 10}],
        },
    });
    let file = export(&app, panel).await.json();
    assert_eq!(
        file["focuses"][0]["construction"],
        json!([{"project": "c1", "change": "new", "id": "Civilian_factory",
                "name": "Civilian factory", "state": "Rheinland", "levels": 3, "factories": 15}])
    );
    assert_eq!(
        file["focuses"][1]["construction"],
        json!([{"project": "c1", "change": "changed", "id": "Civilian_factory",
                "name": "Civilian factory", "state": "Moselland", "levels": 3, "factories": 10,
                "state_before": "Rheinland", "factories_before": 15}])
    );

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["unknown_buildings"], json!([]));
    assert_eq!(body["unknown_states"], json!([]));
}

#[tokio::test]
async fn importing_says_which_buildings_and_states_this_catalog_has_lost() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["focus_construction"] = json!({"Rhineland": [
        {"project": "c1", "building": "Bunker", "state": "50", "levels": 1, "factories": 5},
        {"project": "c2", "building": "Civilian_factory", "state": "999", "levels": 1,
         "factories": 5},
    ]});

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["unknown_buildings"], json!(["Bunker"]));
    assert_eq!(body["unknown_states"], json!(["999"]));
    assert_eq!(
        body["plan"]["focus_construction"]["Rhineland"][0]["building"],
        "Bunker"
    );
}

#[tokio::test]
async fn a_construction_project_takes_at_most_fifteen_factories() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["focus_construction"] = json!({"Rhineland": [
        {"project": "c1", "building": "Civilian_factory", "state": "50", "levels": 1,
         "factories": 16},
    ]});
    let answer = app.post("/api/plans/import", file).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_file_from_before_construction_imports_with_none() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["version"] = json!(8);

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["plan"]["focus_construction"], json!({}));
}

#[tokio::test]
async fn a_file_from_before_production_imports_with_none() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["version"] = json!(5);
    file["technology_designers"] = json!({});

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["plan"]["focus_production"], json!({}));
}

#[tokio::test]
async fn a_line_stopped_by_a_later_focus_is_said_so() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "focus_ids": ["Rhineland", "Anschluss"],
        "focus_production": {
            "Rhineland": [{"line": "l1", "equipment": "Weapons_I", "factories": 4}],
            "Anschluss": [{"line": "l1", "equipment": "Weapons_I", "factories": 0}],
        },
    });
    let file = export(&app, panel).await.json();
    assert_eq!(file["focuses"][1]["production"][0]["change"], "stopped");
}

#[tokio::test]
async fn a_production_line_with_fewer_than_no_factory_is_refused() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["focus_production"] = json!({"Rhineland": [{"equipment": "Weapons_I", "factories": -1}]});

    let answer = app.post("/api/plans/import", file).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(answer.json()["error"].as_str().unwrap().contains("usines"));
}

#[tokio::test]
async fn the_file_carries_the_doctrines_events_and_options_and_names_them() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "focus_ids": ["Rhineland"],
        "focus_doctrines": {"Rhineland": ["Wolfpacks"]},
        "focus_events": {"Rhineland": ["germany.4", "GER_reichskommissariat_norwegen"]},
        "event_options": {"germany.4": 0},
    });
    let file = export(&app, panel).await.json();
    assert_eq!(file["focus_doctrines"], json!({"Rhineland": ["Wolfpacks"]}));
    assert_eq!(file["event_options"], json!({"germany.4": 0}));
    assert_eq!(
        file["focuses"][0]["doctrines"],
        json!([{"id": "Wolfpacks", "name": "Wolfpacks", "folder": "Mer", "track": "Submarines"}])
    );
    assert_eq!(
        file["focuses"][0]["events"],
        json!([
            {"id": "germany.4", "name": "Anschluss", "kind": "event", "option": "Yes"},
            {"id": "GER_reichskommissariat_norwegen", "name": "Reichskommissariat Norwegen",
             "kind": "decision"},
        ])
    );

    let answer = app.post("/api/plans/import", file).await.json();
    assert_eq!(
        answer["plan"]["focus_events"],
        json!({"Rhineland": ["germany.4", "GER_reichskommissariat_norwegen"]})
    );
    assert_eq!(answer["plan"]["event_options"], json!({"germany.4": 0}));
    assert_eq!(answer["unknown_doctrines"], json!([]));
    assert_eq!(answer["unknown_events"], json!([]));
}

#[tokio::test]
async fn importing_says_which_doctrines_and_events_this_catalog_has_lost() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["focus_doctrines"] = json!({"Rhineland": ["Wolfpacks", "Gone"]});
    file["focus_events"] = json!({"Rhineland": ["Lost", "germany.4"]});

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["unknown_doctrines"], json!(["Gone"]));
    assert_eq!(body["unknown_events"], json!(["Lost"]));
    assert_eq!(
        body["plan"]["focus_doctrines"],
        json!({"Rhineland": ["Wolfpacks", "Gone"]})
    );
}

#[tokio::test]
async fn a_file_from_before_doctrines_and_events_imports_with_none() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["version"] = json!(6);

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["plan"]["focus_doctrines"], json!({}));
    assert_eq!(body["plan"]["focus_events"], json!({}));
    assert_eq!(body["plan"]["event_options"], json!({}));
}

#[tokio::test]
async fn the_text_names_the_doctrines_events_and_decisions() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "focus_ids": ["Rhineland"],
        "focus_doctrines": {"Rhineland": ["Superior_Firepower"]},
        "focus_events": {"Rhineland": ["germany.4", "GER_reichskommissariat_norwegen"]},
        "event_options": {"germany.4": 1},
    });
    let text = app.post("/api/plans/export/text", panel).await.body;
    assert!(text.contains("Doctrines : Superior Firepower (Terre)\n"));
    assert!(text.contains("Événements : Anschluss → « No »\n"));
    assert!(text.contains("Décisions : Reichskommissariat Norwegen\n"));
}

#[tokio::test]
async fn the_file_carries_the_tank_designs_and_the_lines_building_them() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "name": "Panzer",
        "focus_ids": ["Rhineland"],
        "focus_designs": {"Rhineland": [
            {"design": "t1", "name": "Panzer III", "chassis": "Basic_Medium_Tank_Chassis",
             "modules": {"engine": "Gasoline_Engine", "special_1": "Basic_Radio"},
             "engine_level": 3},
        ]},
        "focus_production": {"Rhineland": [
            {"line": "l1", "equipment": "design:t1", "factories": 5},
        ]},
    });
    let file = export(&app, panel.clone()).await.json();
    assert_eq!(file["focus_designs"]["Rhineland"][0]["armor_level"], 0);
    assert_eq!(
        file["focuses"][0]["designs"],
        json!([{
            "design": "t1", "name": "Panzer III", "chassis": "Basic Medium Tank Chassis",
            "chassis_id": "Basic_Medium_Tank_Chassis",
            "modules": ["Gasoline Engine", "Basic Radio"], "engine_level": 3, "cost": "5.55",
        }])
    );
    assert_eq!(file["focuses"][0]["production"][0]["name"], "Panzer III");

    let answer = app.post("/api/plans/import", file).await.json();
    let mut designs = panel["focus_designs"].clone();
    designs["Rhineland"][0]["armor_level"] = json!(0);
    assert_eq!(answer["plan"]["focus_designs"], designs);
    assert_eq!(answer["unknown_equipment"], json!([]));
    assert_eq!(answer["unknown_modules"], json!([]));

    let text = app.post("/api/plans/export/text", panel).await;
    assert!(text.body.contains(
        "Conceptions : Panzer III (Basic Medium Tank Chassis : Gasoline Engine, Basic Radio, moteur +3) · coût 5.55"
    ));
    assert!(text.body.contains("Production : 5 usines · Panzer III"));
}

#[tokio::test]
async fn the_file_carries_the_aircraft_designs_by_their_airframe() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "focus_ids": ["Rhineland"],
        "focus_designs": {"Rhineland": [
            {"design": "a1", "kind": "aircraft", "name": "Bf 109", "chassis": "Basic_Small_Airframe",
             "modules": {"weapon_1": "2x_Light_Machine_Gun", "engine": "1x_Engine_I"}},
        ]},
        "focus_production": {"Rhineland": [
            {"line": "l1", "equipment": "design:a1", "factories": 10},
        ]},
    });
    let file = export(&app, panel.clone()).await.json();
    assert_eq!(file["focus_designs"]["Rhineland"][0]["kind"], "aircraft");
    assert_eq!(
        file["focuses"][0]["designs"],
        json!([{
            "design": "a1", "kind": "aircraft", "name": "Bf 109",
            "chassis": "Basic Small Airframe", "chassis_id": "Basic_Small_Airframe",
            "modules": ["2x Light Machine Gun", "1x Engine I"], "cost": "18.00",
        }])
    );
    assert_eq!(file["focuses"][0]["production"][0]["name"], "Bf 109");

    let answer = app.post("/api/plans/import", file).await.json();
    assert_eq!(answer["unknown_modules"], json!([]));
    assert_eq!(
        answer["plan"]["focus_designs"]["Rhineland"][0]["kind"],
        "aircraft"
    );

    let text = app.post("/api/plans/export/text", panel).await;
    assert!(text.body.contains(
        "Conceptions : Bf 109 (Basic Small Airframe : 2x Light Machine Gun, 1x Engine I) · coût 18.00"
    ));
}

#[tokio::test]
async fn the_file_carries_the_ship_designs_by_their_hull() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "focus_ids": ["Rhineland"],
        "focus_designs": {"Rhineland": [
            {"design": "s1", "kind": "ship", "name": "Z1", "chassis": "1936_Destroyer",
             "modules": {"battery": "Light_Battery_I", "engine": "Light_Engine_II"}},
        ]},
        "focus_production": {"Rhineland": [
            {"line": "l1", "equipment": "design:s1", "factories": 5},
        ]},
    });
    let file = export(&app, panel.clone()).await.json();
    assert_eq!(file["focus_designs"]["Rhineland"][0]["kind"], "ship");
    assert_eq!(
        file["focuses"][0]["designs"][0]["chassis"],
        "1936 Destroyer"
    );
    assert_eq!(file["focuses"][0]["designs"][0]["cost"], "678.50");
    assert_eq!(file["focuses"][0]["production"][0]["name"], "Z1");

    let answer = app.post("/api/plans/import", file).await.json();
    assert_eq!(answer["unknown_modules"], json!([]));
    assert_eq!(
        answer["plan"]["focus_designs"]["Rhineland"][0]["kind"],
        "ship"
    );

    let text = app.post("/api/plans/export/text", panel).await;
    assert!(text.body.contains(
        "Conceptions : Z1 (1936 Destroyer : Light Battery I, Light Engine II) · coût 678.50"
    ));
}

#[tokio::test]
async fn an_aircraft_part_is_looked_up_in_the_aircraft_designer() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["focus_designs"] = json!({"Rhineland": [
        {"design": "a1", "kind": "aircraft", "chassis": "Basic_Medium_Tank_Chassis",
         "modules": {"engine": "1x_Engine_I", "special_1": "Gasoline_Engine"}},
    ]});

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(
        body["unknown_modules"],
        json!(["Basic_Medium_Tank_Chassis", "Gasoline_Engine"])
    );
}

#[tokio::test]
async fn importing_says_which_designs_and_modules_are_missing() {
    let app = TestApp::with_production().await;
    let mut file = a_file();
    file["focus_designs"] = json!({"Rhineland": [
        {"design": "t1", "chassis": "Basic_Medium_Tank_Chassis", "modules": {"engine": "Jet"}},
    ]});
    file["focus_production"] = json!({"Rhineland": [
        {"line": "l1", "equipment": "design:t1", "factories": 1},
        {"line": "l2", "equipment": "design:t9", "factories": 1},
    ]});

    let body = app.post("/api/plans/import", file).await.json();
    assert_eq!(body["unknown_modules"], json!(["Jet"]));
    assert_eq!(body["unknown_equipment"], json!(["design:t9"]));
}

#[tokio::test]
async fn a_design_with_a_slot_the_designer_lacks_is_refused() {
    let app = TestApp::with_production().await;
    let panel = json!({
        "focus_ids": ["Rhineland"],
        "focus_designs": {"Rhineland": [{"design": "t1", "chassis": "C", "modules": {"hood": "M"}}]},
    });
    let answer = export(&app, panel).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(
        answer.json()["error"]
            .as_str()
            .unwrap()
            .contains("« hood »")
    );
}
