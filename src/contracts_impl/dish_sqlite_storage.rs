use std::sync::Arc;

use async_sqlite::Pool;
use async_sqlite::rusqlite::{self, OptionalExtension, params_from_iter, types::Value};
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::contracts::DatabaseError;
use crate::contracts::StorageResult;
use crate::contracts::dish_contract::DishesStorage;
use crate::contracts::specification::DishSpecification;
use crate::contracts_impl::converter::parse_record_lifetime;
use crate::models::dish::Dish;
use crate::models::value_objects::{EntityId, Name, NonNegativeFloat, RecordLifetime};

pub struct DishesSqliteStorage {
    connection: Arc<Pool>,
}

impl DishesSqliteStorage {
    pub fn new(connection: Arc<Pool>) -> Self {
        Self { connection }
    }
}

impl DishesStorage for DishesSqliteStorage {
    async fn add(&self, dish: Dish) -> StorageResult<()> {
        const QUERY: &str = "
            INSERT INTO dishes (id, name, kind, output_grams, image, created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ";

        let created_at = dish
            .record_lifetime
            .created_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let updated_at = dish
            .record_lifetime
            .updated_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let deleted_at = dish
            .record_lifetime
            .deleted_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;

        let image: Value = dish
            .image
            .map(Value::from)
            .unwrap_or(Value::Null);

        let parameters: Vec<Value> = vec![
            dish.id.into(),
            dish.name.into(),
            dish.kind.into(),
            dish.output_grams.into(),
            image,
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

    async fn get(&self, specification: DishSpecification) -> StorageResult<Option<Dish>> {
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
            "SELECT id, name, kind, output_grams, image, created_at, updated_at, deleted_at
             FROM dishes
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
                        let kind: Name = row.get(2)?;
                        let output_grams: NonNegativeFloat = row.get(3)?;
                        let image: Option<Name> = row.get(4)?;
                        let record_lifetime: RecordLifetime = parse_record_lifetime(row, 5, 6, 7)?;

                        Ok(Dish {
                            id,
                            name,
                            kind,
                            output_grams,
                            image,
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

    async fn list(&self) -> StorageResult<Vec<Dish>> {
        const QUERY: &str = "
            SELECT id, name, kind, output_grams, image, created_at, updated_at, deleted_at
            FROM dishes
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
                    let kind: Name = row.get(2)?;
                    let output_grams: NonNegativeFloat = row.get(3)?;
                    let image: Option<Name> = row.get(4)?;
                    let record_lifetime: RecordLifetime = parse_record_lifetime(row, 5, 6, 7)?;

                    Ok(Dish {
                        id,
                        name,
                        kind,
                        output_grams,
                        image,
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
        const QUERY: &str = "DELETE FROM dishes WHERE id = ?1";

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

    async fn update(&self, dish: &Dish) -> StorageResult<()> {
        const QUERY: &str = "
            UPDATE dishes
            SET name = ?1, kind = ?2, output_grams = ?3, image = ?4,
                created_at = ?5, updated_at = ?6, deleted_at = ?7
            WHERE id = ?8
        ";

        let created_at = dish
            .record_lifetime
            .created_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let updated_at = dish
            .record_lifetime
            .updated_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let deleted_at = dish
            .record_lifetime
            .deleted_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;

        let image: Value = dish
            .image
            .as_ref()
            .map(|img| Value::from(img.clone()))
            .unwrap_or(Value::Null);

        let parameters: Vec<Value> = vec![
            dish.name.clone().into(),
            dish.kind.clone().into(),
            dish.output_grams.into(),
            image,
            created_at.into(),
            updated_at.into(),
            deleted_at.into(),
            dish.id.into(),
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