//! The page, its assets, the old pages leading to it, and the health check.

mod common;

use axum::body::Body;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH, LOCATION};
use axum::http::{Request, StatusCode};
use common::app::{DATABASE_NAME, TestApp};
use common::{catalog, technologies};
use hoi4_planner::domain::{Catalog, Catalogs, PlanFields, ProductionLine, TechnologyCatalog};
use hoi4_planner::service::{save_draft, save_plan};
use std::collections::BTreeMap;

fn fields(focus_ids: &[&str], start_date: &str) -> PlanFields {
    PlanFields {
        focus_ids: focus_ids.iter().map(ToString::to_string).collect(),
        start_date: Some(start_date.to_string()),
        ..PlanFields::empty()
    }
}

#[tokio::test]
async fn the_page_lists_every_focus() {
    let body = TestApp::with_catalog().await.get("/").await.body;
    assert!(body.contains("Remilitarize the Rhineland"));
    assert!(body.contains("Fortify the Vaterland"));
}

#[tokio::test]
async fn the_page_groups_focuses_under_their_branch() {
    let body = TestApp::with_catalog().await.get("/").await.body;
    assert!(body.contains("data-section=\"Rhineland Branch\""));
    assert!(body.contains("data-section=\"Anschluss Sub-branch\""));
    assert_eq!(body.matches("class=\"branch\"").count(), 2);
}

#[tokio::test]
async fn the_page_links_icons_rather_than_serving_them() {
    let body = TestApp::with_catalog().await.get("/").await.body;
    assert!(body.contains("https://hoi4.paradoxwikis.com/images/"));
}

#[tokio::test]
async fn the_page_carries_what_a_focus_depends_on() {
    let mut focuses = catalog();
    focuses[1].requires = vec![vec!["Anschluss".to_string()]];
    let app = TestApp::serving(Catalogs {
        focuses: Catalog::new(focuses),
        ..Catalogs::default()
    })
    .await;

    let body = app.get("/").await.body;
    assert!(body.contains("data-requires=\"[[&#34;Anschluss&#34;]]\""));
}

#[tokio::test]
async fn the_page_offers_the_saved_plans() {
    let app = TestApp::with_catalog().await;
    save_plan(
        &app.store,
        "Barbarossa rush",
        &fields(&["Anschluss"], "1936-01-01"),
    )
    .await
    .unwrap();
    let body = app.get("/").await.body;
    assert!(body.contains("<option value=\"barbarossa-rush\">Barbarossa rush (1)</option>"));
}

#[tokio::test]
async fn the_page_carries_the_plan_that_was_being_built() {
    let app = TestApp::with_catalog().await;
    save_draft(
        &app.store,
        "Half named",
        &fields(&["Anschluss"], "1937-01-01"),
    )
    .await
    .unwrap();

    let body = app.get("/").await.body;
    assert!(body.contains("data-draft="));
    assert!(body.contains("Half named"));
    assert!(body.contains("1937-01-01"));
}

#[tokio::test]
async fn the_page_draws_with_no_draft_to_pick_up() {
    let body = TestApp::with_catalog().await.get("/").await.body;
    assert!(body.contains("data-draft=\"{}\""));
}

#[tokio::test]
async fn the_page_carries_the_urls_a_plan_travels_through() {
    let body = TestApp::with_catalog().await.get("/").await.body;
    assert!(body.contains("data-export-url=\"api/plans/export\""));
    assert!(body.contains("data-import-url=\"api/plans/import\""));
    assert!(body.contains("data-text-url=\"api/plans/export/text\""));
    assert!(body.contains("id=\"text-dialog\""));
}

#[tokio::test]
async fn every_link_is_relative() {
    // A proxy serves the app under a sub-path it strips: only relative links stay under it.
    let body = TestApp::new().await.get("/").await.body;
    assert!(body.contains("href=\"static/app.css\""));
    assert!(body.contains("href=\"static/favicon.svg\""));
    assert!(body.contains("src=\"static/app.js\""));
    assert!(body.contains("data-plans-url=\"api/plans\""));
    assert!(body.contains("data-draft-url=\"api/draft\""));
    assert!(!body.contains("=\"/"));
}

#[tokio::test]
async fn the_draft_is_not_offered_among_the_saved_plans() {
    let app = TestApp::with_catalog().await;
    save_draft(
        &app.store,
        "Half named",
        &fields(&["Anschluss"], "1936-01-01"),
    )
    .await
    .unwrap();
    assert!(
        !app.get("/")
            .await
            .body
            .contains("<option value=\"~draft\">")
    );
}

#[tokio::test]
async fn the_page_still_draws_when_the_database_fails() {
    let app = TestApp::new().await;
    app.lose_database().await;

    let answer = app.get("/").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(
        answer
            .body
            .contains("Impossible d&#39;accéder à la base de données")
    );
}

#[tokio::test]
async fn the_page_speaks_french() {
    let body = TestApp::with_catalog().await.get("/").await.body;
    assert!(body.contains("<html lang=\"fr\">"));
    assert!(body.contains("Enregistrer"));
    assert!(body.contains("Planificateur"));
}

#[tokio::test]
async fn assets_are_served_and_revalidated() {
    let app = TestApp::new().await;
    for (path, content_type) in [
        ("/static/app.js", "text/javascript; charset=utf-8"),
        ("/static/app.css", "text/css; charset=utf-8"),
        ("/static/favicon.svg", "image/svg+xml"),
    ] {
        let answer = app.get(path).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(answer.headers[CACHE_CONTROL], "no-cache");
        assert_eq!(answer.headers[CONTENT_TYPE], content_type);

        let etag = answer.headers[ETAG].clone();
        let request = Request::get(path)
            .header(IF_NONE_MATCH, etag)
            .body(Body::empty())
            .unwrap();
        assert_eq!(app.send(request).await.status, StatusCode::NOT_MODIFIED);
    }
}

#[tokio::test]
async fn an_asset_that_is_not_compiled_in_is_not_found() {
    let app = TestApp::new().await;
    assert_eq!(
        app.get("/static/nope.js").await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn health_reports_the_catalog_size() {
    let body = TestApp::with_catalog().await.get("/health").await.json();
    assert_eq!(body["status"], "ok");
    assert_eq!(body["focuses"], 3);
    assert_eq!(body["database"], DATABASE_NAME);
}

#[tokio::test]
async fn health_is_degraded_when_the_database_fails() {
    let app = TestApp::new().await;
    app.lose_database().await;

    let answer = app.get("/health").await;
    assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(answer.json()["status"], "degraded");
}

#[tokio::test]
async fn health_reports_the_technologies_too() {
    let body = TestApp::with_technologies()
        .await
        .get("/health")
        .await
        .json();
    assert_eq!(body["technologies"], 3);
}

#[tokio::test]
async fn the_old_pages_lead_to_the_one_page_relatively() {
    let app = TestApp::new().await;
    for path in ["/technologies", "/staff"] {
        let answer = app.get(path).await;
        assert_eq!(answer.status, StatusCode::PERMANENT_REDIRECT);
        assert_eq!(answer.headers[LOCATION], "./");
    }
}

#[tokio::test]
async fn the_page_loads_the_scripts_of_every_tab() {
    let body = TestApp::new().await.get("/").await.body;
    for script in [
        "common.js",
        "technology_screen.js",
        "technologies.js",
        "staff_screen.js",
        "staff.js",
        "production_screen.js",
        "production.js",
        "doctrine_screen.js",
        "doctrines.js",
        "event_screen.js",
        "events.js",
        "comments.js",
        "summary.js",
        "app.js",
    ] {
        assert!(body.contains(&format!("src=\"static/{script}\"")));
    }
    assert!(!body.contains("href=\"technologies\""));
}

#[tokio::test]
async fn the_catalog_is_the_focus_list_alone_the_rest_being_screens() {
    let body = TestApp::new().await.get("/").await.body;
    assert_eq!(body.matches("data-pane=").count(), 1);
    assert!(body.contains("data-pane=\"focus\""));
    for screen in [
        "tech-screen",
        "staff-screen",
        "prod-screen",
        "doct-screen",
        "event-screen",
    ] {
        assert!(body.contains(&format!("<dialog id=\"{screen}\" class=\"screen\"")));
    }
}

#[tokio::test]
async fn the_page_lists_the_research_catalog_by_domain_with_what_each_needs() {
    let mut listed = technologies();
    listed[1].requires = vec![vec!["Construction_I".to_string()]];
    let app = TestApp::serving(Catalogs {
        technologies: TechnologyCatalog::new(listed),
        ..Catalogs::default()
    })
    .await;

    let body = app.get("/").await.body;
    let screen = body.split_once("<dialog id=\"tech-screen\"").unwrap().1;
    let screen = screen.split_once("</dialog>").unwrap().0;
    assert!(screen.contains("Construction II"));
    assert_eq!(screen.matches(" data-tab=").count(), 1);
    assert!(screen.contains("data-requires=\"[[&#34;Construction_I&#34;]]\""));
    assert!(screen.contains("data-year=\"1937\""));
    assert!(screen.contains("data-days=\"220\""));
}

#[tokio::test]
async fn the_research_screen_knows_what_germany_starts_with() {
    let mut listed = technologies();
    listed[0].starting = vec![1936, 1939];
    let app = TestApp::serving(Catalogs {
        technologies: TechnologyCatalog::new(listed),
        ..Catalogs::default()
    })
    .await;

    let body = app.get("/").await.body;
    assert!(body.contains("data-starting=\"1936 1939\""));
    assert!(body.contains("data-starting=\"\""));
}

#[tokio::test]
async fn technologies_are_no_longer_a_tab_of_the_catalog() {
    let body = TestApp::with_technologies().await.get("/").await.body;
    assert!(!body.contains("data-pane=\"tech\""));
    assert!(!body.contains("id=\"tech-pane\""));
    assert!(
        body.contains("<span title=\"Technologies : 🔬 là où un focus en recherche\">Tech.</span>")
    );
}

#[tokio::test]
async fn a_secret_tech_is_drawn_without_a_year() {
    let body = TestApp::with_technologies().await.get("/").await.body;
    assert!(body.contains("Jungle Training"));
    assert!(body.contains("data-year=\"\""));
}

#[tokio::test]
async fn the_page_carries_the_attached_technologies_and_staff_in_the_draft() {
    let app = TestApp::with_technologies().await;
    let mut plan = fields(&["Rhineland"], "1937-06-01");
    plan.focus_technologies =
        BTreeMap::from([("Rhineland".to_string(), vec!["Construction_I".to_string()])]);
    plan.focus_staff = BTreeMap::from([("Rhineland".to_string(), vec!["Krupp".to_string()])]);
    save_draft(&app.store, "Rush", &plan).await.unwrap();

    let body = app.get("/").await.body;
    assert!(
        body.contains(
            "&#34;focus_technologies&#34;:{&#34;Rhineland&#34;:[&#34;Construction_I&#34;]}"
        )
    );
    assert!(body.contains("&#34;focus_staff&#34;:{&#34;Rhineland&#34;:[&#34;Krupp&#34;]}"));
}

#[tokio::test]
async fn the_page_carries_the_comments_in_the_draft_escaped() {
    let app = TestApp::with_catalog().await;
    let mut plan = fields(&["Rhineland"], "1937-06-01");
    plan.focus_comments =
        BTreeMap::from([("Rhineland".to_string(), vec!["<b>\"vite\"</b>".to_string()])]);
    save_draft(&app.store, "Rush", &plan).await.unwrap();

    let body = app.get("/").await.body;
    assert!(body.contains("&#34;focus_comments&#34;:{&#34;Rhineland&#34;:[&#34;&#60;b&#62;\\&#34;vite\\&#34;&#60;/b&#62;&#34;]}"));
    assert!(!body.contains("<b>"));
}

#[tokio::test]
async fn the_plan_has_a_column_for_comments() {
    let body = TestApp::new().await.get("/").await.body;
    assert!(body.contains("<span>Commentaires</span>"));
}

#[tokio::test]
async fn the_page_has_nothing_to_complain_about_when_the_database_answers() {
    let body = TestApp::with_staff().await.get("/").await.body;
    assert_eq!(body.matches("class=\"err\"").count(), 0);
}

#[tokio::test]
async fn the_page_draws_with_every_catalog_when_the_database_fails() {
    let app = TestApp::with_staff().await;
    app.lose_database().await;
    let answer = app.get("/").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.body.matches("class=\"err\"").count(), 1);
    assert!(answer.body.contains("id=\"staff-list\""));
    // The catalogs are the binary's, not the database's.
    assert!(answer.body.contains("Fortify the Vaterland"));
    assert!(answer.body.contains("Franz Halder"));
}

#[tokio::test]
async fn the_tab_scripts_are_served() {
    let app = TestApp::new().await;
    for path in [
        "/static/common.js",
        "/static/snapshots.js",
        "/static/technology_screen.js",
        "/static/technologies.js",
        "/static/staff_screen.js",
        "/static/staff.js",
        "/static/production_screen.js",
        "/static/production.js",
        "/static/construction_screen.js",
        "/static/construction.js",
        "/static/doctrine_screen.js",
        "/static/doctrines.js",
        "/static/event_screen.js",
        "/static/events.js",
        "/static/comments.js",
        "/static/summary.js",
    ] {
        assert_eq!(app.get(path).await.status, StatusCode::OK);
    }
}

#[tokio::test]
async fn the_plan_can_be_shown_as_a_summary_beside_the_text() {
    let body = TestApp::new().await.get("/").await.body;
    assert!(body.contains("id=\"summary-button\""));
    assert!(body.contains("<dialog id=\"summary-dialog\">"));
}

#[tokio::test]
async fn health_reports_the_staff_too() {
    let body = TestApp::with_staff().await.get("/health").await.json();
    assert_eq!(body["staff"], 4);
}

/// The members the recruitment screen draws, from its hidden list.
fn staff_list(body: &str) -> &str {
    let list = body.split_once("id=\"staff-list\"").unwrap().1;
    list.split_once("</dialog>").unwrap().0
}

#[tokio::test]
async fn the_recruitment_screen_lists_the_staff_with_their_post_and_what_each_needs() {
    let body = TestApp::with_staff().await.get("/").await.body;
    let screen = body.split_once("<dialog id=\"staff-screen\"").unwrap().1;
    let screen = screen.split_once("</dialog>").unwrap().0;
    assert_eq!(screen.matches(" data-tab=").count(), 4);
    let staff = staff_list(&body);
    assert!(staff.contains("Heinz Guderian"));
    assert!(staff.contains("data-post=\"Industrial concerns\""));
    assert!(staff.contains("data-requires=\"[[&#34;Rhineland&#34;]]\""));
}

#[tokio::test]
async fn the_staff_are_no_longer_a_tab_of_the_catalog() {
    let body = TestApp::with_staff().await.get("/").await.body;
    assert!(!body.contains("data-pane=\"staff\""));
    assert!(!body.contains("id=\"staff-pane\""));
}

#[tokio::test]
async fn the_designers_are_left_out_of_the_staff_and_handed_to_the_technologies() {
    let body = TestApp::with_staff().await.get("/").await.body;
    let staff = staff_list(&body);
    let designers = body.split_once("id=\"designer-list\"").unwrap().1;
    let designers = designers.split_once("<dialog").unwrap().0;

    assert!(designers.contains("data-id=\"Porsche\" data-post=\"Tank designers\""));
    assert!(!designers.contains("Krupp"));
    assert!(!staff.contains("Tank designers"));
    assert_eq!(staff.matches("class=\"row\"").count(), 3);
}

#[tokio::test]
async fn a_member_with_no_portrait_is_handed_over_without_one() {
    let body = TestApp::with_staff().await.get("/").await.body;
    assert!(staff_list(&body).contains("data-icon=\"\""));
}

#[tokio::test]
async fn health_reports_the_equipment_too() {
    let body = TestApp::with_production().await.get("/health").await.json();
    assert_eq!(body["equipment"], 2);
}

#[tokio::test]
async fn the_plan_has_a_column_for_production_construction_doctrines_and_events() {
    let body = TestApp::new().await.get("/").await.body;
    assert!(body.contains(
        "<span title=\"État-major : 🎖️ là où un focus recrute\">É.-M.</span><span title=\"Production : 🔧 là où un focus la modifie\">Prod.</span>\
         <span title=\"Construction : 🏗️ là où un focus la modifie\">Cons.</span>\
         <span title=\"Doctrines : 📜 là où un focus en prend\">Doct.</span>\
         <span title=\"Événements et décisions : 📰 là où un focus en prévoit\">Év.</span>\
         <span>Commentaires</span>"
    ));
}

#[tokio::test]
async fn health_reports_the_doctrines_and_events_too() {
    let body = TestApp::with_production().await.get("/health").await.json();
    assert_eq!(body["doctrines"], 3);
    assert_eq!(body["events"], 2);
    assert_eq!(body["buildings"], 2);
    assert_eq!(body["states"], 2);
}

#[tokio::test]
async fn the_construction_screen_lists_the_buildings_by_tab_and_the_german_states() {
    let body = TestApp::with_production().await.get("/").await.body;
    let screen = body
        .split_once("<dialog id=\"cons-screen\" class=\"screen\"")
        .unwrap()
        .1;
    let screen = screen.split_once("</dialog>").unwrap().0;
    assert_eq!(screen.matches(" data-tab=").count(), 3);
    let buildings = screen.split_once("id=\"cons-list\"").unwrap().1;
    assert!(buildings.contains("data-id=\"Civilian_factory\""));
    assert!(buildings.contains("data-group=\"État\""));
    assert!(screen.contains("<option value=\"51\">Moselland</option>"));
    let states = screen.split_once("id=\"state-list\"").unwrap().1;
    assert!(states.contains("data-name=\"Rheinland\""));
    assert!(states.contains("data-infrastructure=\"4\" data-slots=\"6\""));
}

#[tokio::test]
async fn the_doctrine_screen_has_a_tab_per_folder_and_each_doctrine_s_slot() {
    let body = TestApp::with_production().await.get("/").await.body;
    let screen = body.split_once("<dialog id=\"doct-screen\"").unwrap().1;
    let screen = screen.split_once("</dialog>").unwrap().0;
    assert_eq!(screen.matches(" data-tab=").count(), 2);
    assert!(screen.contains("data-tab=\"Mer\""));
    let doctrines = screen.split_once("id=\"doct-list\"").unwrap().1;
    assert_eq!(doctrines.matches("class=\"row\"").count(), 3);
    assert!(doctrines.contains("data-slot=\"Grandes doctrines\""));
    assert!(doctrines.contains("data-slot=\"Submarines\""));
    assert!(doctrines.contains("data-grand data-starting"));
}

#[tokio::test]
async fn the_page_lists_the_events_and_decisions_with_what_they_need() {
    let body = TestApp::with_production().await.get("/").await.body;
    let events = body.split_once("id=\"event-list\"").unwrap().1;
    assert!(events.contains("data-id=\"germany.4\""));
    assert!(events.contains("data-kind=\"event\""));
    assert!(events.contains("data-requires=\"[[&#34;Anschluss&#34;]]\""));
    assert!(events.contains("data-options=\"[&#34;Yes&#34;,&#34;No&#34;]\""));
    assert!(events.contains("data-kind=\"decision\""));
    assert!(events.contains("data-cost=\"25\""));
    assert!(events.contains("data-section=\"Reichskommissariat decisions\""));
}

#[tokio::test]
async fn the_page_carries_the_doctrines_events_and_options_in_the_draft() {
    let app = TestApp::with_production().await;
    let plan = PlanFields {
        focus_doctrines: BTreeMap::from([("Rhineland".to_string(), vec!["Wolfpacks".to_string()])]),
        focus_events: BTreeMap::from([("Rhineland".to_string(), vec!["germany.4".to_string()])]),
        event_options: BTreeMap::from([("germany.4".to_string(), 1)]),
        ..fields(&["Rhineland"], "1936-01-01")
    };
    save_draft(&app.store, "", &plan).await.unwrap();

    let body = app.get("/").await.body;
    assert!(body.contains("&#34;focus_doctrines&#34;:{&#34;Rhineland&#34;:[&#34;Wolfpacks&#34;]}"));
    assert!(body.contains("&#34;focus_events&#34;:{&#34;Rhineland&#34;:[&#34;germany.4&#34;]}"));
    assert!(body.contains("&#34;event_options&#34;:{&#34;germany.4&#34;:1}"));
}

#[tokio::test]
async fn the_production_screen_lists_the_items_with_their_technology_and_cost() {
    let body = TestApp::with_production().await.get("/").await.body;
    let screen = body.split_once("<dialog id=\"prod-screen\"").unwrap().1;
    let items = screen.split_once("id=\"prod-list\"").unwrap().1;
    assert!(items.contains("data-id=\"Weapons_I\""));
    assert!(items.contains("data-technology=\"Construction_I\""));
    assert!(items.contains("coût 0,5"));
    assert!(items.contains("data-cost=\"500\" data-naval"));
    for tab in ["land", "armor", "air", "naval"] {
        assert!(screen.contains(&format!("data-tab=\"{tab}\"")));
    }
}

#[tokio::test]
async fn production_is_no_longer_a_tab_of_the_catalog() {
    let body = TestApp::with_production().await.get("/").await.body;
    assert!(!body.contains("data-pane=\"prod\""));
    assert!(!body.contains("id=\"prod-pane\""));
}

#[tokio::test]
async fn the_page_carries_the_production_lines_in_the_draft() {
    let app = TestApp::with_production().await;
    let plan = PlanFields {
        focus_production: BTreeMap::from([(
            "Rhineland".to_string(),
            vec![ProductionLine {
                line: "l1".to_string(),
                equipment: "Weapons_I".to_string(),
                factories: 10,
                designer: Some("Porsche".to_string()),
            }],
        )]),
        ..fields(&["Rhineland"], "1936-01-01")
    };
    save_draft(&app.store, "", &plan).await.unwrap();

    let body = app.get("/").await.body;
    assert!(body.contains(
        "&#34;focus_production&#34;:{&#34;Rhineland&#34;:[{&#34;line&#34;:&#34;l1&#34;,\
         &#34;equipment&#34;:&#34;Weapons_I&#34;,&#34;factories&#34;:10,&#34;designer&#34;:&#34;Porsche&#34;}]}"
    ));
}

#[tokio::test]
async fn the_page_carries_each_focus_s_description_and_effects_once() {
    let mut focuses = catalog();
    focuses[0].description = "Defend the \"Reich\".".to_string();
    focuses[0].effects = vec![
        "Gets a spirit:".to_string(),
        "  Fort speed: +20%".to_string(),
    ];
    let app = TestApp::serving(Catalogs {
        focuses: Catalog::new(focuses.clone()),
        ..Catalogs::default()
    })
    .await;

    let body = app.get("/").await.body;
    let texts = body
        .split_once("id=\"focus-texts\" data-texts=\"")
        .unwrap()
        .1;
    let texts = texts.split_once('"').unwrap().0.replace("&#34;", "\"");
    let texts: serde_json::Value = serde_json::from_str(&texts.replace("&#92;", "\\")).unwrap();
    assert_eq!(
        texts[&focuses[0].id],
        serde_json::json!({
            "description": "Defend the \"Reich\".",
            "effects": ["Gets a spirit:", "  Fort speed: +20%"],
        })
    );
    assert_eq!(texts.as_object().unwrap().len(), 1);
}

#[tokio::test]
async fn the_design_screen_is_handed_the_tank_designer() {
    let body = TestApp::with_production().await.get("/").await.body;
    let screen = body.split_once("<dialog id=\"design-screen\"").unwrap().1;
    let screen = screen.split_once("</dialog>").unwrap().0;
    assert!(screen.contains("id=\"tk-board\""));
    let designer = screen
        .split_once("id=\"tank-designer\" data-designer=\"")
        .unwrap()
        .1;
    assert!(designer.contains("Basic_Medium_Tank_Chassis"));
    assert!(designer.contains("Gasoline_Engine"));
    assert!(body.contains("<script src=\"static/designs.js\"></script>"));
}

#[tokio::test]
async fn the_design_screen_is_handed_the_aircraft_designer() {
    let body = TestApp::with_production().await.get("/").await.body;
    let screen = body.split_once("<dialog id=\"design-screen\"").unwrap().1;
    let screen = screen.split_once("</dialog>").unwrap().0;
    let designer = screen
        .split_once("id=\"aircraft-designer\" data-designer=\"")
        .unwrap()
        .1;
    assert!(designer.contains("Basic_Small_Airframe"));
    assert!(designer.contains("2x_Light_Machine_Gun"));
    assert!(body.contains("<script src=\"static/design_kinds.js\"></script>"));
}

#[tokio::test]
async fn the_design_screen_is_handed_the_ship_designer() {
    let body = TestApp::with_production().await.get("/").await.body;
    let screen = body.split_once("<dialog id=\"design-screen\"").unwrap().1;
    let screen = screen.split_once("</dialog>").unwrap().0;
    let designer = screen
        .split_once("id=\"ship-designer\" data-designer=\"")
        .unwrap()
        .1;
    assert!(designer.contains("1936_Destroyer"));
    assert!(designer.contains("Light_Battery_I"));
}
