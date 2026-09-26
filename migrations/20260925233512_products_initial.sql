-- Add migration script here
CREATE TABLE IF NOT EXISTS products (
    id                  BLOB PRIMARY KEY NOT NULL,
    name                TEXT NOT NULL,
    calories_per_100g   REAL NOT NULL,
    weight_grams        REAL NOT NULL,
    price_per_kg        REAL NOT NULL,
    created_at          TEXT NOT NULL,
    updated_at          TEXT,
    deleted_at          TEXT
);