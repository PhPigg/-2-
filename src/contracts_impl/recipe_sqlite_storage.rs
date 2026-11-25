use std::path::PathBuf;

use async_sqlite::rusqlite::{params_from_iter, types::Value};
use async_sqlite::{JournalMode, Pool, PoolBuilder};
use uuid::Uuid;

use crate::contracts::recipe_contract::RecipesStorage;
use crate::models::recipe::Recipe;

pub struct RecipesSqliteStorage {
    connection: Pool,
}

impl RecipesSqliteStorage {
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

impl RecipesStorage for RecipesSqliteStorage {
    async fn add(&self, recipe: Recipe) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            INSERT INTO recipes (id, dish_id, cooking_time_min, technology,
                                 created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ";

        let parameters: Vec<Value> = vec![
            recipe.id.value().into(),
            recipe.dish_id.value().into(),
            recipe.cooking_time_min.value().into(),
            recipe.technology.into_inner().into(),
            crate::utils::fmt(recipe.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(recipe.record_lifetime.updated_at).into(),
            crate::utils::fmt_opt(recipe.record_lifetime.deleted_at).into(),
        ];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn get(&self, uuid: Uuid) -> Result<Option<Recipe>, Box<dyn std::error::Error>> {
        const QUERY: &str = "
            SELECT id, dish_id, cooking_time_min, technology,
                   created_at, updated_at, deleted_at
            FROM recipes
            WHERE id = ?1
        ";

        let parameters: Vec<Value> = vec![uuid.into()];

        let row = self
            .connection
            .conn(move |connection| {
                let result = connection.query_row(QUERY, params_from_iter(parameters), |row| {
                    let id: Uuid = row.get(0)?;
                    let dish_id: Uuid = row.get(1)?;
                    let cooking_time_min: i32 = row.get(2)?;
                    let technology: String = row.get(3)?;
                    let created_at: String = row.get(4)?;
                    let updated_at: Option<String> = row.get(5)?;
                    let deleted_at: Option<String> = row.get(6)?;

                    Ok((
                        id,
                        dish_id,
                        cooking_time_min,
                        technology,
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

        let Some((id, dish_id, cooking_time_min, technology, created_at, updated_at, deleted_at)) =
            row
        else {
            return Ok(None);
        };

        let recipe = Recipe::create(
            id,
            dish_id,
            cooking_time_min,
            technology,
            crate::utils::parse(&created_at)?,
            crate::utils::parse_opt(updated_at)?,
            crate::utils::parse_opt(deleted_at)?,
        )?;

        Ok(Some(recipe))
    }

    async fn remove(&self, uuid: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "DELETE FROM recipes WHERE id = ?1";

        let parameters: Vec<Value> = vec![uuid.into()];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn update(&self, recipe: &Recipe) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            UPDATE recipes
            SET dish_id = ?1, cooking_time_min = ?2, technology = ?3,
                created_at = ?4, updated_at = ?5, deleted_at = ?6
            WHERE id = ?7
        ";

        let parameters: Vec<Value> = vec![
            recipe.dish_id.value().into(),
            recipe.cooking_time_min.value().into(),
            recipe.technology.clone().into_inner().into(),
            crate::utils::fmt(recipe.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(recipe.record_lifetime.updated_at).into(),
            crate::utils::fmt_opt(recipe.record_lifetime.deleted_at).into(),
            recipe.id.value().into(),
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
