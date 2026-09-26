use std::path::PathBuf;

use async_sqlite::rusqlite::{params_from_iter, types::Value};
use async_sqlite::{JournalMode, Pool, PoolBuilder};
use uuid::Uuid;

use crate::contracts::dish_contract::DishesStorage;
use crate::models::dish::Dish;

pub struct DishesSqliteStorage {
    connection: Pool,
}

impl DishesSqliteStorage {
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

impl DishesStorage for DishesSqliteStorage {
    async fn add(&self, dish: Dish) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            INSERT INTO dishes (id, name, kind, output_grams, image, created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ";

        let parameters: Vec<Value> = vec![
            dish.id.into(),
            dish.name.into(),
            dish.kind.into(),
            dish.output_grams.into(),
            dish.image.into(),
            crate::utils::fmt(dish.created_at).into(),
            crate::utils::fmt_opt(dish.updated_at).into(),
            crate::utils::fmt_opt(dish.deleted_at).into(),
        ];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn get(&self, uuid: Uuid) -> Result<Option<Dish>, Box<dyn std::error::Error>> {
        const QUERY: &str = "
            SELECT id, name, kind, output_grams, image, created_at, updated_at, deleted_at
            FROM dishes
            WHERE id = ?1
        ";

        let parameters: Vec<Value> = vec![uuid.into()];

        let row = self
            .connection
            .conn(move |connection| {
                let result = connection.query_row(QUERY, params_from_iter(parameters), |row| {
                    let id: Uuid = row.get(0)?;
                    let name: String = row.get(1)?;
                    let kind: String = row.get(2)?;
                    let output_grams: f32 = row.get(3)?;
                    let image: Option<String> = row.get(4)?;
                    let created_at: String = row.get(5)?;
                    let updated_at: Option<String> = row.get(6)?;
                    let deleted_at: Option<String> = row.get(7)?;

                    Ok((
                        id,
                        name,
                        kind,
                        output_grams,
                        image,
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

        let Some((id, name, kind, output_grams, image, created_at, updated_at, deleted_at)) = row
        else {
            return Ok(None);
        };

        Ok(Some(Dish {
            id,
            name,
            kind,
            output_grams,
            image,
            created_at: crate::utils::parse(&created_at)?,
            updated_at: crate::utils::parse_opt(updated_at)?,
            deleted_at: crate::utils::parse_opt(deleted_at)?,
        }))
    }

    async fn get_all(&self) -> Result<Vec<Dish>, Box<dyn std::error::Error>> {
        const QUERY: &str = "
            SELECT id, name, kind, output_grams, image, created_at, updated_at, deleted_at
            FROM dishes
        ";

        let rows = self
            .connection
            .conn(move |connection| {
                let mut stmt = connection.prepare(QUERY)?;
                let iter = stmt.query_map([], |row| {
                    let id: Uuid = row.get(0)?;
                    let name: String = row.get(1)?;
                    let kind: String = row.get(2)?;
                    let output_grams: f32 = row.get(3)?;
                    let image: Option<String> = row.get(4)?;
                    let created_at: String = row.get(5)?;
                    let updated_at: Option<String> = row.get(6)?;
                    let deleted_at: Option<String> = row.get(7)?;

                    Ok((
                        id,
                        name,
                        kind,
                        output_grams,
                        image,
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

        let mut dishes = Vec::with_capacity(rows.len());
        for (id, name, kind, output_grams, image, created_at, updated_at, deleted_at) in rows {
            dishes.push(Dish {
                id,
                name,
                kind,
                output_grams,
                image,
                created_at: crate::utils::parse(&created_at)?,
                updated_at: crate::utils::parse_opt(updated_at)?,
                deleted_at: crate::utils::parse_opt(deleted_at)?,
            });
        }

        Ok(dishes)
    }

    async fn remove(&self, uuid: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "DELETE FROM dishes WHERE id = ?1";

        let parameters: Vec<Value> = vec![uuid.into()];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn update(&self, dish: &Dish) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            UPDATE dishes
            SET name = ?1, kind = ?2, output_grams = ?3, image = ?4,
                created_at = ?5, updated_at = ?6, deleted_at = ?7
            WHERE id = ?8
        ";

        let parameters: Vec<Value> = vec![
            dish.name.clone().into(),
            dish.kind.clone().into(),
            dish.output_grams.into(),
            dish.image.clone().into(),
            crate::utils::fmt(dish.created_at).into(),
            crate::utils::fmt_opt(dish.updated_at).into(),
            crate::utils::fmt_opt(dish.deleted_at).into(),
            dish.id.into(),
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
