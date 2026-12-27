CREATE INDEX sign_in_attempts_by_email ON sign_in_attempts (action, email, made_at);
CREATE INDEX sign_in_attempts_by_visitor ON sign_in_attempts (action, visitor, made_at);
CREATE INDEX sign_in_attempts_by_action ON sign_in_attempts (action, made_at);
CREATE INDEX sign_in_attempts_by_age ON sign_in_attempts (made_at);
