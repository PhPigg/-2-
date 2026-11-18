use std::sync::Arc;
use ohkami::{Ohkami, Route, fang::Context};

mod contracts;
mod contracts_impl;
mod models;
mod utils;
mod http;

use contracts_impl::cooking_sqlite_storage::CookingsSqliteStorage;
use contracts_impl::dish_sqlite_storage::DishesSqliteStorage;
use contracts_impl::product_sqlite_storage::ProductsSqliteStorage;
use contracts_impl::recipe_sqlite_storage::RecipesSqliteStorage;
use http::{
    RequestContext,
    cooking_http::{add_cooking, get_cooking, remove_cooking, update_cooking},
    dish_http::{add_dish, get_dish, remove_dish, update_dish},
    product_http::{add_product, get_product, remove_product, update_product},
    recipe_http::{add_recipe, get_recipe, remove_recipe, update_recipe},
};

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

fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL не задан в .env")
        .replace("sqlite://", "");

    run_migrations(&database_url);

    smol::block_on(async {
        let cookings_storage = Arc::new(CookingsSqliteStorage::new(&database_url).await);
        let dishes_storage = Arc::new(DishesSqliteStorage::new(&database_url).await);
        let products_storage = Arc::new(ProductsSqliteStorage::new(&database_url).await);
        let recipes_storage = Arc::new(RecipesSqliteStorage::new(&database_url).await);

        let request_context = RequestContext::new(
            cookings_storage,
            dishes_storage,
            products_storage,
            recipes_storage,
        );

        Ohkami::new((
            Context::new(request_context),
            // Продукты
            "/add-product".POST(add_product),
            "/products/:id"
                .GET(get_product)
                .PUT(update_product)
                .DELETE(remove_product),
            // Блюда
            "/add-dish".POST(add_dish),
            "/dishes/:id"
                .GET(get_dish)
                .PUT(update_dish)
                .DELETE(remove_dish),
            // Приготовления
            "/add-cooking".POST(add_cooking),
            "/cookings/:id"
                .GET(get_cooking)
                .PUT(update_cooking)
                .DELETE(remove_cooking),
            // Рецепты
            "/add-recipe".POST(add_recipe),
            "/recipes/:id"
                .GET(get_recipe)
                .PUT(update_recipe)
                .DELETE(remove_recipe),
        ))
        .howl("localhost:3000")
        .await;
    });
}
