-- Add migration script here
CREATE TABLE IF NOT EXISTS cookings (
    id              BLOB PRIMARY KEY NOT NULL,
    dish_id         BLOB NOT NULL,
    portions        INTEGER NOT NULL,
    cooked_at       TEXT NOT NULL,
    created_at      TEXT NOT NULL,
    deleted_at      TEXT,

    CONSTRAINT dishes_fk
    FOREIGN KEY (dish_id) REFERENCES dishes(id)
);