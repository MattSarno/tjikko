CREATE TABLE gardens (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users (id),
    name TEXT NOT NULL,
    -- month and day only, such as 05-15, because it repeats every year
    growing_season_start TEXT NOT NULL,
    growing_season_end TEXT NOT NULL
);

CREATE TABLE seasons (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    garden_id BIGINT NOT NULL REFERENCES gardens (id),
    starts_on DATE NOT NULL,
    ends_on DATE NOT NULL
);

CREATE INDEX gardens_by_user ON gardens (user_id);
CREATE INDEX seasons_by_garden ON seasons (garden_id);
