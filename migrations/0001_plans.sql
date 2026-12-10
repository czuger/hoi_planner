-- The plans, the draft included under its fixed slug. Each map of a plan is a JSON object keyed
-- by focus, technology or event id, and `focus_ids` a JSON list: they are only ever read whole,
-- and a plan may hold ids the catalogs have lost, so nothing joins them to anything.
CREATE TABLE plans (
    id INTEGER PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    focus_ids TEXT NOT NULL CHECK (json_valid(focus_ids)),
    start_date TEXT NOT NULL,
    days_per_focus INTEGER NOT NULL,
    focus_days TEXT NOT NULL CHECK (json_valid(focus_days)),
    focus_technologies TEXT NOT NULL CHECK (json_valid(focus_technologies)),
    focus_staff TEXT NOT NULL CHECK (json_valid(focus_staff)),
    focus_comments TEXT NOT NULL CHECK (json_valid(focus_comments)),
    technology_designers TEXT NOT NULL CHECK (json_valid(technology_designers)),
    focus_production TEXT NOT NULL CHECK (json_valid(focus_production)),
    focus_doctrines TEXT NOT NULL CHECK (json_valid(focus_doctrines)),
    focus_events TEXT NOT NULL CHECK (json_valid(focus_events)),
    event_options TEXT NOT NULL CHECK (json_valid(event_options)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
) STRICT;

CREATE INDEX plans_updated_at ON plans (updated_at);
