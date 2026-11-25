use std::path::PathBuf;

use async_sqlite::rusqlite::{
    params_from_iter,
    types::{ToSql, ToSqlOutput, Value, ValueRef},
};
use async_sqlite::{JournalMode, Pool, PoolBuilder};
use uuid::Uuid;

use crate::contracts::recipe_contract::RecipesStorage;
use crate::contracts::specification::SqlSpecification;
use crate::models::recipe::Recipe;
use crate::models::value_objects::{EntityId, Name, PositiveInt, RecordLifetime};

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

impl RecipesStorage for RecipesSqliteStorage {
    async fn add(&self, recipe: Recipe) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            INSERT INTO recipes (id, dish_id, cooking_time_min, technology,
                                 created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ";

        let parameters: Vec<Value> = vec![
            to_sql_value(&recipe.id),
            to_sql_value(&recipe.dish_id),
            to_sql_value(&recipe.cooking_time_min),
            to_sql_value(&recipe.technology),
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
                    let id: EntityId = row.get(0)?;
                    let dish_id: EntityId = row.get(1)?;
                    let cooking_time_min: PositiveInt = row.get(2)?;
                    let technology: Name = row.get(3)?;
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

        let record_lifetime = RecordLifetime::create(
            crate::utils::parse(&created_at)?,
            crate::utils::parse_opt(updated_at)?,
            crate::utils::parse_opt(deleted_at)?,
        )?;

        Ok(Some(Recipe {
            id,
            dish_id,
            cooking_time_min,
            technology,
            record_lifetime,
        }))
    }

    async fn find_by_spec<S: SqlSpecification>(
        &self,
        spec: &S,
    ) -> Result<Vec<Recipe>, Box<dyn std::error::Error>> {
        let (where_clause, parameters) = spec.to_sql_where();
        let query = format!(
            "SELECT id, dish_id, cooking_time_min, technology, created_at, updated_at, deleted_at
             FROM recipes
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
                        row.get::<_, EntityId>(1)?,
                        row.get::<_, PositiveInt>(2)?,
                        row.get::<_, Name>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, Option<String>>(6)?,
                    ))
                })?;

                let mut items = Vec::new();
                for item in mapped {
                    items.push(item?);
                }
                Ok(items)
            })
            .await?;

        let mut recipes = Vec::with_capacity(rows.len());
        for (id, dish_id, cooking_time_min, technology, created_at, updated_at, deleted_at) in rows
        {
            let record_lifetime = RecordLifetime::create(
                crate::utils::parse(&created_at)?,
                crate::utils::parse_opt(updated_at)?,
                crate::utils::parse_opt(deleted_at)?,
            )?;

            recipes.push(Recipe {
                id,
                dish_id,
                cooking_time_min,
                technology,
                record_lifetime,
            });
        }

        Ok(recipes)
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
            to_sql_value(&recipe.dish_id),
            to_sql_value(&recipe.cooking_time_min),
            to_sql_value(&recipe.technology),
            crate::utils::fmt(recipe.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(recipe.record_lifetime.updated_at).into(),
            crate::utils::fmt_opt(recipe.record_lifetime.deleted_at).into(),
            to_sql_value(&recipe.id),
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
