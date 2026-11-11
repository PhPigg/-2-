use ohkami::{Ohkami, Route};

mod contracts;
mod contracts_impl;
mod models;
mod utils;
mod http;

use contracts::dish_contract::DishesStorage;
use contracts::product_contract::ProductsStorage;
use contracts_impl::dish_sqlite_storage::DishesSqliteStorage;
use contracts_impl::product_sqlite_storage::ProductsSqliteStorage;
use models::dish::Dish;
use models::product::Product;

fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL не задан в .env")
        .replace("sqlite://", "");

    smol::block_on(async {

        Ohkami::new((
            "/add-item".POST(http::add_item),
            "/remove-item".DELETE(http::remove_item),
            "/update-item".PUT(http::update_item),
            "/get-item".GET(http::get_item),
        ))
        .howl("localhost:3000")
        .await;
    });

}
