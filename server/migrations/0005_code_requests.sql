CREATE TABLE code_requests (
    email TEXT PRIMARY KEY,
    browser_id_hash BYTEA NOT NULL,
    asked_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX code_requests_by_age ON code_requests (asked_at);
