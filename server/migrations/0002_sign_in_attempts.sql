CREATE TABLE sign_in_attempts (
    action TEXT NOT NULL CHECK (action IN ('ask for code', 'try code')),
    email TEXT NOT NULL,
    visitor TEXT NOT NULL,
    made_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
