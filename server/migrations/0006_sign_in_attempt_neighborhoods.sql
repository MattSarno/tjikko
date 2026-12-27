ALTER TABLE sign_in_attempts ADD COLUMN neighborhood TEXT;

CREATE INDEX sign_in_attempts_by_neighborhood
    ON sign_in_attempts (action, neighborhood, made_at);
