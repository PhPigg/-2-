-- Add migration script here
CREATE TABLE IF NOT EXISTS dishes (
    id              BLOB PRIMARY KEY NOT NULL,
    name            TEXT NOT NULL,
    kind            TEXT NOT NULL,
    output_grams    REAL NOT NULL,
    image           TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT,
    deleted_at      TEXT
);