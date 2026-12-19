-- The tank designs of a plan: a JSON object of `{focus id: [design]}`, each design made on
-- that focus and dated by it.
ALTER TABLE plans
    ADD COLUMN focus_designs TEXT NOT NULL DEFAULT '{}'
    CHECK (json_valid(focus_designs));
