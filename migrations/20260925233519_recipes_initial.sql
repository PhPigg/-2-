-- Add migration script here
CREATE TABLE IF NOT EXISTS recipes (
    id                  BLOB PRIMARY KEY NOT NULL,
    dish_id             BLOB NOT NULL,
    cooking_time_min    INTEGER NOT NULL,
    technology          TEXT NOT NULL,
    created_at          TEXT NOT NULL,
    updated_at          TEXT,
    deleted_at          TEXT,

    CONSTRAINT dishes_fk
    FOREIGN KEY (dish_id) REFERENCES dishes(id)
);