CREATE TABLE users (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    neon_id TEXT NOT NULL UNIQUE,
    -- not unique: people are matched on neon_id, never on email
    email TEXT NOT NULL
);

CREATE TABLE sessions (
    -- SHA-256 of the session ID, so reading this table signs nobody in
    id_hash BYTEA PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users (id)
);
