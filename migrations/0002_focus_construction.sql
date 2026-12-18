-- The construction projects of a plan, kept like its production lines: a JSON object of
-- `{focus id: [project]}`, each project as it stands from that focus's date.
ALTER TABLE plans
    ADD COLUMN focus_construction TEXT NOT NULL DEFAULT '{}'
    CHECK (json_valid(focus_construction));
