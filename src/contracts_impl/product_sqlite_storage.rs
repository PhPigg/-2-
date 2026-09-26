use std::path::PathBuf;

use async_sqlite::rusqlite::{params_from_iter, types::Value};
use async_sqlite::{JournalMode, Pool, PoolBuilder};
use uuid::Uuid;

use crate::contracts::product_contract::ProductsStorage;
use crate::models::product::Product;

pub struct ProductsSqliteStorage {
    connection: Pool,
}

impl ProductsSqliteStorage {
    pub async fn new(database_url: &str) -> Self {
        let path_buf: PathBuf = PathBuf::from(database_url);
        let builder: PoolBuilder = PoolBuilder::new()
            .path(path_buf)
            .journal_mode(JournalMode::Wal)
            .num_conns(10);
        let connection: Pool = builder.open().await.expect("Database creation error");
        Self { connection }
    }
}

impl ProductsStorage for ProductsSqliteStorage {
    async fn add(&self, product: Product) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            INSERT INTO products (id, name, calories_per_100g, weight_grams, price_per_kg,
                                  created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ";

        let parameters: Vec<Value> = vec![
            product.id.into(),
            product.name.into(),
            product.calories_per_100g.into(),
            product.weight_grams.into(),
            product.price_per_kg.into(),
            crate::utils::fmt(product.created_at).into(),
            crate::utils::fmt_opt(product.updated_at).into(),
            crate::utils::fmt_opt(product.deleted_at).into(),
        ];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn get(&self, uuid: Uuid) -> Result<Option<Product>, Box<dyn std::error::Error>> {
        const QUERY: &str = "
            SELECT id, name, calories_per_100g, weight_grams, price_per_kg,
                   created_at, updated_at, deleted_at
            FROM products
            WHERE id = ?1
        ";

        let parameters: Vec<Value> = vec![uuid.into()];

        let row = self
            .connection
            .conn(move |connection| {
                let result = connection.query_row(QUERY, params_from_iter(parameters), |row| {
                    let id: Uuid = row.get(0)?;
                    let name: String = row.get(1)?;
                    let calories_per_100g: f32 = row.get(2)?;
                    let weight_grams: f32 = row.get(3)?;
                    let price_per_kg: f32 = row.get(4)?;
                    let created_at: String = row.get(5)?;
                    let updated_at: Option<String> = row.get(6)?;
                    let deleted_at: Option<String> = row.get(7)?;

                    Ok((
                        id,
                        name,
                        calories_per_100g,
                        weight_grams,
                        price_per_kg,
                        created_at,
                        updated_at,
                        deleted_at,
                    ))
                });

                match result {
                    Ok(tuple) => Ok(Some(tuple)),
                    Err(async_sqlite::rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                    Err(e) => Err(e),
                }
            })
            .await?;

        let Some((
            id,
            name,
            calories_per_100g,
            weight_grams,
            price_per_kg,
            created_at,
            updated_at,
            deleted_at,
        )) = row
        else {
            return Ok(None);
        };

        Ok(Some(Product {
            id,
            name,
            calories_per_100g,
            weight_grams,
            price_per_kg,
            created_at: crate::utils::parse(&created_at)?,
            updated_at: crate::utils::parse_opt(updated_at)?,
            deleted_at: crate::utils::parse_opt(deleted_at)?,
        }))
    }

    async fn get_all(&self) -> Result<Vec<Product>, Box<dyn std::error::Error>> {
        const QUERY: &str = "
            SELECT id, name, calories_per_100g, weight_grams, price_per_kg,
                   created_at, updated_at, deleted_at
            FROM products
        ";

        let rows = self
            .connection
            .conn(move |connection| {
                let mut stmt = connection.prepare(QUERY)?;
                let iter = stmt.query_map([], |row| {
                    let id: Uuid = row.get(0)?;
                    let name: String = row.get(1)?;
                    let calories_per_100g: f32 = row.get(2)?;
                    let weight_grams: f32 = row.get(3)?;
                    let price_per_kg: f32 = row.get(4)?;
                    let created_at: String = row.get(5)?;
                    let updated_at: Option<String> = row.get(6)?;
                    let deleted_at: Option<String> = row.get(7)?;

                    Ok((
                        id,
                        name,
                        calories_per_100g,
                        weight_grams,
                        price_per_kg,
                        created_at,
                        updated_at,
                        deleted_at,
                    ))
                })?;

                let mut result = Vec::new();
                for row in iter {
                    result.push(row?);
                }
                Ok(result)
            })
            .await?;

        let mut products = Vec::with_capacity(rows.len());
        for (
            id,
            name,
            calories_per_100g,
            weight_grams,
            price_per_kg,
            created_at,
            updated_at,
            deleted_at,
        ) in rows
        {
            products.push(Product {
                id,
                name,
                calories_per_100g,
                weight_grams,
                price_per_kg,
                created_at: crate::utils::parse(&created_at)?,
                updated_at: crate::utils::parse_opt(updated_at)?,
                deleted_at: crate::utils::parse_opt(deleted_at)?,
            });
        }

        Ok(products)
    }

    async fn remove(&self, uuid: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "DELETE FROM products WHERE id = ?1";

        let parameters: Vec<Value> = vec![uuid.into()];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn update(&self, product: &Product) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            UPDATE products
            SET name = ?1, calories_per_100g = ?2, weight_grams = ?3, price_per_kg = ?4,
                created_at = ?5, updated_at = ?6, deleted_at = ?7
            WHERE id = ?8
        ";

        let parameters: Vec<Value> = vec![
            product.name.clone().into(),
            product.calories_per_100g.into(),
            product.weight_grams.into(),
            product.price_per_kg.into(),
            crate::utils::fmt(product.created_at).into(),
            crate::utils::fmt_opt(product.updated_at).into(),
            crate::utils::fmt_opt(product.deleted_at).into(),
            product.id.into(),
        ];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }
}
