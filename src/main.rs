use std::path::PathBuf;
use std::sync::Arc;

use async_sqlite::{JournalMode, Pool, PoolBuilder};

mod contracts;
mod contracts_impl;
mod http;
mod models;
mod utils;

use http::root;

fn run_migrations(database_url: &str) {
    let conn = rusqlite::Connection::open(database_url)
        .expect("Не удалось открыть БД для миграций");

    conn.execute_batch(include_str!("../migrations/20260925233502_dishes_initial.sql"))
        .expect("Ошибка миграции dishes");
    conn.execute_batch(include_str!("../migrations/20260925233512_products_initial.sql"))
        .expect("Ошибка миграции products");
    conn.execute_batch(include_str!("../migrations/20260925233519_recipes_initial.sql"))
        .expect("Ошибка миграции recipes");
    conn.execute_batch(include_str!("../migrations/20260925233528_cookings_initial.sql"))
        .expect("Ошибка миграции cookings");
}

async fn create_db_pool(database_url: &str, max_conns: usize) -> Pool {
    PoolBuilder::new()
        .path(PathBuf::from(database_url))
        .journal_mode(JournalMode::Wal)
        .num_conns(max_conns)
        .open()
        .await
        .expect("Database creation error")
}

fn main() -> smol::io::Result<()> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL не задан в .env")
        .replace("sqlite://", "");

    run_migrations(&database_url);

    smol::block_on(async {
        let db_connection_pool = create_db_pool(&database_url, 10).await;
        let db_connection_pool = Arc::new(db_connection_pool);

        root(db_connection_pool)
            .howl("localhost:3000")
            .await;

        Ok(())
    })
}