use std::sync::Arc;

use async_sqlite::Pool;
use async_sqlite::rusqlite::{self, OptionalExtension, params_from_iter, types::Value};
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use crate::contracts::DatabaseError;
use crate::contracts::StorageResult;
use crate::contracts::recipe_contract::RecipesStorage;
use crate::contracts::specification::RecipeSpecification;
use crate::contracts_impl::converter::parse_record_lifetime;
use crate::models::recipe::Recipe;
use crate::models::value_objects::{EntityId, Name, PositiveInt, RecordLifetime};

pub struct RecipesSqliteStorage {
    connection: Arc<Pool>,
}

impl RecipesSqliteStorage {
    pub fn new(connection: Arc<Pool>) -> Self {
        Self { connection }
    }
}

impl RecipesStorage for RecipesSqliteStorage {
    async fn add(&self, recipe: Recipe) -> StorageResult<()> {
        const QUERY: &str = "
            INSERT INTO recipes (id, dish_id, cooking_time_min, technology,
                                 created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ";

        let created_at = recipe
            .record_lifetime
            .created_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let updated_at = recipe
            .record_lifetime
            .updated_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let deleted_at = recipe
            .record_lifetime
            .deleted_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;

        let parameters: Vec<Value> = vec![
            recipe.id.into(),
            recipe.dish_id.into(),
            recipe.cooking_time_min.into(),
            recipe.technology.into(),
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

    async fn get(&self, specification: RecipeSpecification) -> StorageResult<Option<Recipe>> {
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
            "SELECT id, dish_id, cooking_time_min, technology,
                    created_at, updated_at, deleted_at
             FROM recipes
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
                        let cooking_time_min: PositiveInt = row.get(2)?;
                        let technology: Name = row.get(3)?;
                        let record_lifetime: RecordLifetime = parse_record_lifetime(row, 4, 5, 6)?;

                        Ok(Recipe {
                            id,
                            dish_id,
                            cooking_time_min,
                            technology,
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

    async fn list(&self) -> StorageResult<Vec<Recipe>> {
        const QUERY: &str = "
            SELECT id, dish_id, cooking_time_min, technology,
                   created_at, updated_at, deleted_at
            FROM recipes
            WHERE deleted_at IS NULL
            ORDER BY created_at DESC
        ";

        let result = self
            .connection
            .conn(move |connection| {
                let mut statement = connection.prepare(QUERY)?;
                let rows = statement.query_map([], |row| {
                    let id: EntityId = row.get(0)?;
                    let dish_id: EntityId = row.get(1)?;
                    let cooking_time_min: PositiveInt = row.get(2)?;
                    let technology: Name = row.get(3)?;
                    let record_lifetime: RecordLifetime = parse_record_lifetime(row, 4, 5, 6)?;

                    Ok(Recipe {
                        id,
                        dish_id,
                        cooking_time_min,
                        technology,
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
        const QUERY: &str = "DELETE FROM recipes WHERE id = ?1";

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

    async fn update(&self, recipe: &Recipe) -> StorageResult<()> {
        const QUERY: &str = "
            UPDATE recipes
            SET dish_id = ?1, cooking_time_min = ?2, technology = ?3,
                created_at = ?4, updated_at = ?5, deleted_at = ?6
            WHERE id = ?7
        ";

        let created_at = recipe
            .record_lifetime
            .created_at
            .format(&Rfc3339)
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let updated_at = recipe
            .record_lifetime
            .updated_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;
        let deleted_at = recipe
            .record_lifetime
            .deleted_at
            .map(|date| date.format(&Rfc3339))
            .transpose()
            .map_err(|_| DatabaseError::EntryMappingError)?;

        let parameters: Vec<Value> = vec![
            recipe.dish_id.into(),
            recipe.cooking_time_min.into(),
            recipe.technology.clone().into(),
            created_at.into(),
            updated_at.into(),
            deleted_at.into(),
            recipe.id.into(),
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