mod contracts;
mod contracts_impl;
mod models;
mod utils;

use contracts::dish_contract::DishesStorage;
use contracts::product_contract::ProductsStorage;
use contracts_impl::dish_sqlite_storage::DishesSqliteStorage;
use contracts_impl::product_sqlite_storage::ProductsSqliteStorage;
use models::dish::Dish;
use models::product::Product;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL не задан в .env")
        .replace("sqlite://", "");

    smol::block_on(async {
        let dishes_storage = DishesSqliteStorage::new(&database_url).await;
        let products_storage = ProductsSqliteStorage::new(&database_url).await;

        let dish = Dish::create_new(
            "Борщ".to_string(),
            "суп".to_string(),
            300.0,
            Some("borsch.jpg".to_string()),
        );
        let dish_id = dish.id;
        dishes_storage.add(dish).await?;

        let product = Product::create_new("Свёкла".to_string(), 43.0, 150.0, 45.0);
        let product_id = product.id;
        products_storage.add(product).await?;

        let dish_from_db = dishes_storage.get(dish_id).await?;
        let product_from_db = products_storage.get(product_id).await?;

        println!("Блюдо из БД: {:?}", dish_from_db.map(|d| d.name));
        println!("Продукт из БД: {:?}", product_from_db.map(|p| p.name));

        let all_dishes = dishes_storage.get_all().await?;
        let all_products = products_storage.get_all().await?;
        println!(
            "Всего блюд: {}, продуктов: {}",
            all_dishes.len(),
            all_products.len()
        );

        Ok::<(), Box<dyn std::error::Error>>(())
    })?;

    Ok(())
}
