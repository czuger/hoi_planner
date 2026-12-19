use std::collections::BTreeMap;

use chrono::Utc;
use serde::Serialize;
use serde::de::DeserializeOwned;
use sqlx::FromRow;

use crate::db::store::Store;
use crate::domain::rules::DEFAULT_START_TEXT;
use crate::domain::{DRAFT_PLAN_ID, Plan, PlanFields, assign_line_ids};
use crate::error::AppError;

/// The columns of a plan, in the order `PlanRow` reads them; a macro, as sqlx takes only
/// SQL known at compile time.
macro_rules! columns {
    () => {
        "slug, name, focus_ids, start_date, days_per_focus, focus_days, focus_technologies, \
         focus_staff, focus_comments, technology_designers, focus_production, focus_construction, \
         focus_designs, focus_doctrines, focus_events, event_options, created_at, updated_at"
    };
}

/// A plan as stored: its lists and maps as JSON text.
#[derive(FromRow)]
struct PlanRow {
    slug: String,
    name: String,
    focus_ids: String,
    start_date: String,
    days_per_focus: i64,
    focus_days: String,
    focus_technologies: String,
    focus_staff: String,
    focus_comments: String,
    technology_designers: String,
    focus_production: String,
    focus_construction: String,
    focus_designs: String,
    focus_doctrines: String,
    focus_events: String,
    event_options: String,
    created_at: String,
    updated_at: String,
}

/// A plan about to be stored, under an id chosen by the caller.
#[derive(Debug, Clone)]
pub struct NewPlan<'a> {
    /// A slug of the name, or the draft's fixed id.
    pub id: &'a str,
    /// What the person typed.
    pub name: &'a str,
    /// The plan itself.
    pub fields: &'a PlanFields,
}

/// The `plans` table: the saved plans, and the draft under its fixed slug.
#[derive(Debug, Clone)]
pub struct PlanRecord;

impl PlanRecord {
    /// Every saved plan, most recently touched first; the draft is left out.
    ///
    /// # Errors
    /// Fails when the database does or a stored plan cannot be read.
    pub async fn list_saved(store: &Store) -> Result<Vec<Plan>, AppError> {
        let rows: Vec<PlanRow> = sqlx::query_as(concat!(
            "SELECT ",
            columns!(),
            " FROM plans WHERE slug <> ? ORDER BY updated_at DESC, slug ASC"
        ))
        .bind(DRAFT_PLAN_ID)
        .fetch_all(store.reader())
        .await?;
        rows.into_iter().map(into_plan).collect()
    }

    /// One plan, or `None` when there is no such id.
    ///
    /// # Errors
    /// Fails when the database does or the stored plan cannot be read.
    pub async fn find(store: &Store, plan_id: &str) -> Result<Option<Plan>, AppError> {
        let row: Option<PlanRow> =
            sqlx::query_as(concat!("SELECT ", columns!(), " FROM plans WHERE slug = ?"))
                .bind(plan_id)
                .fetch_optional(store.reader())
                .await?;
        row.map(into_plan).transpose()
    }

    /// Writes one plan and hands back what was stored.
    ///
    /// `created_at` is kept from an existing plan, as an overwrite is the same plan revised.
    /// `focus_days` is trimmed to the order being stored: a focus dragged out of the plan
    /// takes its term with it, rather than leaving a mark nothing on the page can see or clear.
    /// `focus_technologies`, `focus_staff`, `focus_comments`, `focus_production`,
    /// `focus_construction`, `focus_designs`, `focus_doctrines` and `focus_events` are trimmed the same way, as what a focus carries
    /// has no date without it, and a comment no line to sit on.
    /// A technology keeps its designer, and an event its option, only while it is still in the
    /// plan.
    ///
    /// # Errors
    /// Fails when the database does or the stored plan cannot be read back.
    pub async fn store(store: &Store, plan: NewPlan<'_>) -> Result<Plan, AppError> {
        let fields = plan.fields;
        let stamp = now();
        let mut query = sqlx::query_as::<_, PlanRow>(UPSERT)
            .bind(plan.id)
            .bind(plan.name)
            .bind(to_json(&fields.focus_ids)?)
            .bind(fields.start_date.as_deref().unwrap_or(DEFAULT_START_TEXT))
            .bind(fields.days_per_focus);
        for column in trimmed_columns(fields)? {
            query = query.bind(column);
        }
        let row = query
            .bind(&stamp)
            .bind(&stamp)
            .fetch_one(store.writer())
            .await?;
        into_plan(row)
    }

    /// Throws one plan away, and says whether there was one to throw.
    ///
    /// # Errors
    /// Fails when the database does.
    pub async fn delete(store: &Store, plan_id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM plans WHERE slug = ?")
            .bind(plan_id)
            .execute(store.writer())
            .await?;
        Ok(result.rows_affected() > 0)
    }
}

const UPSERT: &str = concat!(
    "INSERT INTO plans (",
    columns!(),
    ") VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
     ON CONFLICT (slug) DO UPDATE SET
         name = excluded.name,
         focus_ids = excluded.focus_ids,
         start_date = excluded.start_date,
         days_per_focus = excluded.days_per_focus,
         focus_days = excluded.focus_days,
         focus_technologies = excluded.focus_technologies,
         focus_staff = excluded.focus_staff,
         focus_comments = excluded.focus_comments,
         technology_designers = excluded.technology_designers,
         focus_production = excluded.focus_production,
         focus_construction = excluded.focus_construction,
         focus_designs = excluded.focus_designs,
         focus_doctrines = excluded.focus_doctrines,
         focus_events = excluded.focus_events,
         event_options = excluded.event_options,
         updated_at = excluded.updated_at
     RETURNING ",
    columns!()
);

/// The maps of a plan, trimmed to its order, as JSON in the order `UPSERT` binds them: from
/// `focus_days` to `event_options`.
fn trimmed_columns(fields: &PlanFields) -> Result<[String; 11], AppError> {
    let order = &fields.focus_ids;
    let focus_days: BTreeMap<&String, i64> = fields
        .focus_days
        .iter()
        .filter(|(focus_id, _)| order.contains(focus_id))
        .map(|(focus_id, days)| (focus_id, *days))
        .collect();
    let focus_technologies = attached_to_order(&fields.focus_technologies, order);
    let focus_events = attached_to_order(&fields.focus_events, order);
    Ok([
        to_json(&focus_days)?,
        to_json(&focus_technologies)?,
        to_json(&attached_to_order(&fields.focus_staff, order))?,
        to_json(&attached_to_order(&fields.focus_comments, order))?,
        to_json(&tags_in_plan(
            &fields.technology_designers,
            &focus_technologies,
        ))?,
        to_json(&attached_to_order(&fields.focus_production, order))?,
        to_json(&attached_to_order(&fields.focus_construction, order))?,
        to_json(&attached_to_order(&fields.focus_designs, order))?,
        to_json(&attached_to_order(&fields.focus_doctrines, order))?,
        to_json(&focus_events)?,
        to_json(&tags_in_plan(&fields.event_options, &focus_events))?,
    ])
}

/// What the focuses of `focus_ids` carry (ids, comments, production lines or projects), leaving out the
/// focuses no longer planned and the empty lists.
fn attached_to_order<'a, T>(
    attached: &'a BTreeMap<String, Vec<T>>,
    focus_ids: &[String],
) -> BTreeMap<&'a String, &'a Vec<T>> {
    attached
        .iter()
        .filter(|(focus_id, ids)| !ids.is_empty() && focus_ids.contains(focus_id))
        .collect()
}

/// The tags (a technology's designer, an event's option) whose id is attached to a focus of
/// the plan.
fn tags_in_plan<'a, T>(
    tags: &'a BTreeMap<String, T>,
    attached: &BTreeMap<&String, &Vec<String>>,
) -> BTreeMap<&'a String, &'a T> {
    tags.iter()
        .filter(|(id, _)| attached.values().any(|ids| ids.contains(id)))
        .collect()
}

fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<String, AppError> {
    serde_json::to_string(value).map_err(AppError::Json)
}

fn from_json<T: DeserializeOwned>(text: &str) -> Result<T, AppError> {
    serde_json::from_str(text).map_err(AppError::StoredPlan)
}

/// UTC to the microsecond, as text that sorts chronologically.
fn now() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}

fn into_plan(row: PlanRow) -> Result<Plan, AppError> {
    // A plan stored before lines could change has none numbered.
    let mut focus_production = from_json(&row.focus_production)?;
    assign_line_ids(&mut focus_production);
    Ok(Plan {
        id: row.slug,
        name: row.name,
        focus_ids: from_json(&row.focus_ids)?,
        start_date: row.start_date,
        days_per_focus: row.days_per_focus,
        focus_days: from_json(&row.focus_days)?,
        focus_technologies: from_json(&row.focus_technologies)?,
        focus_staff: from_json(&row.focus_staff)?,
        focus_comments: from_json(&row.focus_comments)?,
        technology_designers: from_json(&row.technology_designers)?,
        focus_production,
        focus_construction: from_json(&row.focus_construction)?,
        focus_designs: from_json(&row.focus_designs)?,
        focus_doctrines: from_json(&row.focus_doctrines)?,
        focus_events: from_json(&row.focus_events)?,
        event_options: from_json(&row.event_options)?,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}
