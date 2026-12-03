use std::sync::Arc;

use async_sqlite::Pool;
use async_sqlite::rusqlite::{self, OptionalExtension, params_from_iter, types::Value};
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::contracts::DatabaseError;
use crate::contracts::StorageResult;
use crate::contracts::cooking_contract::CookingsStorage;
use crate::contracts::specification::CookingSpecification;
use crate::contracts_impl::converter::{parse_offset_datetime, parse_optional_offset_datetime};
use crate::models::cooking::Cooking;
use crate::models::value_objects::{EntityId, PositiveInt, RecordLifetime};

pub struct CookingsSqliteStorage {
    connection: Arc<Pool>,
}

impl CookingsSqliteStorage {
    pub fn new(connection: Arc<Pool>) -> Self {
        Self { connection }
    }
}

impl CookingsStorage for CookingsSqliteStorage {
    async fn add(&self, cooking: Cooking) -> StorageResult<()> {
        const QUERY: &str = "
            INSERT INTO cookings (id, dish_id, portions, cooked_at, created_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        ";

        let cooked_at = cooking
            .cooked_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let created_at = cooking
            .record_lifetime
            .created_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let deleted_at = cooking
            .record_lifetime
            .deleted_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;

        let parameters: Vec<Value> = vec![
            cooking.id.into(),
            cooking.dish_id.into(),
            cooking.portions.into(),
            cooked_at.into(),
            created_at.into(),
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

    async fn get(&self, specification: CookingSpecification) -> StorageResult<Option<Cooking>> {
        let mut filters: Vec<&str> = Vec::new();
        let mut parameters: Vec<Value> = Vec::new();

        if let Some(id) = specification.id {
            filters.push("id = ?");
            parameters.push(id.into());
        }

        if let Some(dish_id) = specification.dish_id {
            filters.push("dish_id = ?");
            parameters.push(dish_id.into());
        }

        if filters.is_empty() {
            return Ok(None);
        }

        let query = format!(
            "SELECT id, dish_id, portions, cooked_at, created_at, deleted_at
             FROM cookings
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
                        let dish_id: EntityId = row.get(1)?;
                        let portions: PositiveInt = row.get(2)?;
                        let cooked_at = parse_offset_datetime(row, 3)?;
                        let created_at = parse_offset_datetime(row, 4)?;
                        let deleted_at = parse_optional_offset_datetime(row, 5)?;

                        let record_lifetime =
                            RecordLifetime::create(created_at, None, deleted_at).map_err(
                                |error| {
                                    rusqlite::Error::FromSqlConversionFailure(
                                        4,
                                        rusqlite::types::Type::Text,
                                        Box::new(error),
                                    )
                                },
                            )?;

                        Ok(Cooking {
                            id,
                            dish_id,
                            portions,
                            cooked_at,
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

    async fn list(&self) -> StorageResult<Vec<Cooking>> {
        const QUERY: &str = "
            SELECT id, dish_id, portions, cooked_at, created_at, deleted_at
            FROM cookings
            WHERE deleted_at IS NULL
            ORDER BY cooked_at DESC
        ";

        let result = self
            .connection
            .conn(move |connection| {
                let mut statement = connection.prepare(QUERY)?;
                let rows = statement.query_map([], |row| {
                    let id: EntityId = row.get(0)?;
                    let dish_id: EntityId = row.get(1)?;
                    let portions: PositiveInt = row.get(2)?;
                    let cooked_at = parse_offset_datetime(row, 3)?;
                    let created_at = parse_offset_datetime(row, 4)?;
                    let deleted_at = parse_optional_offset_datetime(row, 5)?;

                    let record_lifetime =
                        RecordLifetime::create(created_at, None, deleted_at).map_err(|error| {
                            rusqlite::Error::FromSqlConversionFailure(
                                4,
                                rusqlite::types::Type::Text,
                                Box::new(error),
                            )
                        })?;

                    Ok(Cooking {
                        id,
                        dish_id,
                        portions,
                        cooked_at,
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
        const QUERY: &str = "DELETE FROM cookings WHERE id = ?1";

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

    async fn update(&self, cooking: &Cooking) -> StorageResult<()> {
        const QUERY: &str = "
            UPDATE cookings
            SET dish_id = ?1, portions = ?2, cooked_at = ?3,
                created_at = ?4, deleted_at = ?5
            WHERE id = ?6
        ";

        let cooked_at = cooking
            .cooked_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let created_at = cooking
            .record_lifetime
            .created_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let deleted_at = cooking
            .record_lifetime
            .deleted_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;

        let parameters: Vec<Value> = vec![
            cooking.dish_id.into(),
            cooking.portions.into(),
            cooked_at.into(),
            created_at.into(),
            deleted_at.into(),
            cooking.id.into(),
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