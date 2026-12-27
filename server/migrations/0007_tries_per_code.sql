ALTER TABLE code_requests ADD COLUMN tries INTEGER NOT NULL DEFAULT 0;

DROP INDEX code_requests_by_age;
