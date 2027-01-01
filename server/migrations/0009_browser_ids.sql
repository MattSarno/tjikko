-- the ID a garden's browser gave it, which recognizes a copy left in a browser
ALTER TABLE gardens ADD COLUMN browser_id TEXT;

UPDATE gardens SET browser_id = gen_random_uuid();

ALTER TABLE gardens ALTER COLUMN browser_id SET NOT NULL;
