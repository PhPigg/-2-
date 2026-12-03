use std::sync::Arc;

use async_sqlite::Pool;
use async_sqlite::rusqlite::{self, OptionalExtension, params_from_iter, types::Value};
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::contracts::DatabaseError;
use crate::contracts::StorageResult;
use crate::contracts::product_contract::ProductsStorage;
use crate::contracts::specification::ProductSpecification;
use crate::contracts_impl::converter::parse_record_lifetime;
use crate::models::product::Product;
use crate::models::value_objects::{EntityId, Name, NonNegativeFloat, RecordLifetime};

pub struct ProductsSqliteStorage {
    connection: Arc<Pool>,
}

impl ProductsSqliteStorage {
    pub fn new(connection: Arc<Pool>) -> Self {
        Self { connection }
    }
}

impl ProductsStorage for ProductsSqliteStorage {
    async fn add(&self, product: Product) -> StorageResult<()> {
        const QUERY: &str = "
            INSERT INTO products (id, name, calories_per_100g, weight_grams, price_per_kg,
                                  created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ";

        let created_at = product
            .record_lifetime
            .created_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let updated_at = product
            .record_lifetime
            .updated_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let deleted_at = product
            .record_lifetime
            .deleted_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;

        let parameters: Vec<Value> = vec![
            product.id.into(),
            product.name.into(),
            product.calories_per_100g.into(),
            product.weight_grams.into(),
            product.price_per_kg.into(),
            created_at.into(),
            updated_at.into(),
            deleted_at.into(),
        ];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await
            .map_err(|_| DatabaseError::ConnectionError)?;

        Ok(())
    }

    async fn get(&self, specification: ProductSpecification) -> StorageResult<Option<Product>> {
        let mut filters: Vec<&str> = Vec::new();
        let mut parameters: Vec<Value> = Vec::new();

        if let Some(id) = specification.id {
            filters.push("id = ?");
            parameters.push(id.into());
        }

        if let Some(name) = specification.name {
            filters.push("name = ?");
            parameters.push(name.into());
        }

        if filters.is_empty() {
            return Ok(None);
        }

        let query = format!(
            "SELECT id, name, calories_per_100g, weight_grams, price_per_kg,
                    created_at, updated_at, deleted_at
             FROM products
             WHERE deleted_at IS NULL AND {}",
            filters.join(" AND ")
        );

        let result = self
            .connection
            .conn(move |connection| {
                let mut statement = connection.prepare(&query)?;
                statement
                    .query_row(params_from_iter(parameters), |row| {
                        let id: EntityId = row.get(0)?;
                        let name: Name = row.get(1)?;
                        let calories_per_100g: NonNegativeFloat = row.get(2)?;
                        let weight_grams: NonNegativeFloat = row.get(3)?;
                        let price_per_kg: NonNegativeFloat = row.get(4)?;
                        let record_lifetime: RecordLifetime = parse_record_lifetime(row, 5, 6, 7)?;

                        Ok(Product {
                            id,
                            name,
                            calories_per_100g,
                            weight_grams,
                            price_per_kg,
                            record_lifetime,
                        })
                    })
                    .optional()
            })
            .await
            .map_err(|err| match err {
                async_sqlite::Error::Rusqlite(rusqlite::Error::FromSqlConversionFailure(..)) => {
                    DatabaseError::EntryMappingError
                }
                _ => DatabaseError::ConnectionError,
            })?;

        Ok(result)
    }

    async fn list(&self) -> StorageResult<Vec<Product>> {
        const QUERY: &str = "
            SELECT id, name, calories_per_100g, weight_grams, price_per_kg,
                   created_at, updated_at, deleted_at
            FROM products
            WHERE deleted_at IS NULL
            ORDER BY created_at DESC
        ";

        let result = self
            .connection
            .conn(move |connection| {
                let mut statement = connection.prepare(QUERY)?;
                let rows = statement.query_map([], |row| {
                    let id: EntityId = row.get(0)?;
                    let name: Name = row.get(1)?;
                    let calories_per_100g: NonNegativeFloat = row.get(2)?;
                    let weight_grams: NonNegativeFloat = row.get(3)?;
                    let price_per_kg: NonNegativeFloat = row.get(4)?;
                    let record_lifetime: RecordLifetime = parse_record_lifetime(row, 5, 6, 7)?;

                    Ok(Product {
                        id,
                        name,
                        calories_per_100g,
                        weight_grams,
                        price_per_kg,
                        record_lifetime,
                    })
                })?;

                let mut items = Vec::new();
                for row in rows {
                    items.push(row?);
                }
                Ok(items)
            })
            .await
            .map_err(|err| match err {
                async_sqlite::Error::Rusqlite(rusqlite::Error::FromSqlConversionFailure(..)) => {
                    DatabaseError::EntryMappingError
                }
                _ => DatabaseError::ConnectionError,
            })?;

        Ok(result)
    }

    async fn remove(&self, uuid: Uuid) -> StorageResult<()> {
        const QUERY: &str = "DELETE FROM products WHERE id = ?1";

        let parameters: Vec<Value> = vec![uuid.into()];

        let affected = self
            .connection
            .conn(move |connection| connection.execute(QUERY, params_from_iter(parameters)))
            .await
            .map_err(|_| DatabaseError::ConnectionError)?;

        if affected == 0 {
            return Err(DatabaseError::NoChangedEntriesError);
        }

        Ok(())
    }

    async fn update(&self, product: &Product) -> StorageResult<()> {
        const QUERY: &str = "
            UPDATE products
            SET name = ?1, calories_per_100g = ?2, weight_grams = ?3, price_per_kg = ?4,
                created_at = ?5, updated_at = ?6, deleted_at = ?7
            WHERE id = ?8
        ";

        let created_at = product
            .record_lifetime
            .created_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let updated_at = product
            .record_lifetime
            .updated_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let deleted_at = product
            .record_lifetime
            .deleted_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;

        let parameters: Vec<Value> = vec![
            product.name.clone().into(),
            product.calories_per_100g.into(),
            product.weight_grams.into(),
            product.price_per_kg.into(),
            created_at.into(),
            updated_at.into(),
            deleted_at.into(),
            product.id.into(),
        ];

        let affected = self
            .connection
            .conn(move |connection| connection.execute(QUERY, params_from_iter(parameters)))
            .await
            .map_err(|_| DatabaseError::ConnectionError)?;

        if affected == 0 {
            return Err(DatabaseError::NoChangedEntriesError);
        }

        Ok(())
    }
}