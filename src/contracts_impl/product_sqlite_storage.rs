use std::path::PathBuf;

use async_sqlite::rusqlite::{
    params_from_iter,
    types::{ToSql, ToSqlOutput, Value, ValueRef},
};
use async_sqlite::{JournalMode, Pool, PoolBuilder};
use uuid::Uuid;

use crate::contracts::product_contract::ProductsStorage;
use crate::contracts::specification::SqlSpecification;
use crate::models::product::Product;
use crate::models::value_objects::{EntityId, Name, NonNegativeFloat, RecordLifetime};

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

fn to_sql_value<T: ToSql>(val: &T) -> Value {
    match val.to_sql().expect("SQL conversion error") {
        ToSqlOutput::Owned(v) => v,
        ToSqlOutput::Borrowed(v) => match v {
            ValueRef::Null => Value::Null,
            ValueRef::Integer(i) => Value::Integer(i),
            ValueRef::Real(f) => Value::Real(f),
            ValueRef::Text(t) => Value::Text(String::from_utf8_lossy(t).into_owned()),
            ValueRef::Blob(b) => Value::Blob(b.to_vec()),
        },
        _ => Value::Null,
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
            to_sql_value(&product.id),
            to_sql_value(&product.name),
            to_sql_value(&product.calories_per_100g),
            to_sql_value(&product.weight_grams),
            to_sql_value(&product.price_per_kg),
            crate::utils::fmt(product.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(product.record_lifetime.updated_at).into(),
            crate::utils::fmt_opt(product.record_lifetime.deleted_at).into(),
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
                    let id: EntityId = row.get(0)?;
                    let name: Name = row.get(1)?;
                    let calories_per_100g: NonNegativeFloat = row.get(2)?;
                    let weight_grams: NonNegativeFloat = row.get(3)?;
                    let price_per_kg: NonNegativeFloat = row.get(4)?;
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

        let record_lifetime = RecordLifetime::create(
            crate::utils::parse(&created_at)?,
            crate::utils::parse_opt(updated_at)?,
            crate::utils::parse_opt(deleted_at)?,
        )?;

        Ok(Some(Product {
            id,
            name,
            calories_per_100g,
            weight_grams,
            price_per_kg,
            record_lifetime,
        }))
    }

    async fn find_by_spec<S: SqlSpecification>(
        &self,
        spec: &S,
    ) -> Result<Vec<Product>, Box<dyn std::error::Error>> {
        let (where_clause, parameters) = spec.to_sql_where();
        let query = format!(
            "SELECT id, name, calories_per_100g, weight_grams, price_per_kg,
                    created_at, updated_at, deleted_at
             FROM products
             WHERE {}",
            where_clause
        );

        let rows = self
            .connection
            .conn(move |connection| {
                let mut stmt = connection.prepare(&query)?;
                let mapped = stmt.query_map(params_from_iter(parameters), |row| {
                    Ok((
                        row.get::<_, EntityId>(0)?,
                        row.get::<_, Name>(1)?,
                        row.get::<_, NonNegativeFloat>(2)?,
                        row.get::<_, NonNegativeFloat>(3)?,
                        row.get::<_, NonNegativeFloat>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, Option<String>>(6)?,
                        row.get::<_, Option<String>>(7)?,
                    ))
                })?;

                let mut items = Vec::new();
                for item in mapped {
                    items.push(item?);
                }
                Ok(items)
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
            let record_lifetime = RecordLifetime::create(
                crate::utils::parse(&created_at)?,
                crate::utils::parse_opt(updated_at)?,
                crate::utils::parse_opt(deleted_at)?,
            )?;

            products.push(Product {
                id,
                name,
                calories_per_100g,
                weight_grams,
                price_per_kg,
                record_lifetime,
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
            to_sql_value(&product.name),
            to_sql_value(&product.calories_per_100g),
            to_sql_value(&product.weight_grams),
            to_sql_value(&product.price_per_kg),
            crate::utils::fmt(product.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(product.record_lifetime.updated_at).into(),
            crate::utils::fmt_opt(product.record_lifetime.deleted_at).into(),
            to_sql_value(&product.id),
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
