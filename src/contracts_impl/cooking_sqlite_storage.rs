use std::path::PathBuf;

use async_sqlite::rusqlite::{params_from_iter, types::Value};
use async_sqlite::{JournalMode, Pool, PoolBuilder};
use uuid::Uuid;

use crate::contracts::cooking_contract::CookingsStorage;
use crate::models::cooking::Cooking;

pub struct CookingsSqliteStorage {
    connection: Pool,
}

impl CookingsSqliteStorage {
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

impl CookingsStorage for CookingsSqliteStorage {
    async fn add(&self, cooking: Cooking) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            INSERT INTO cookings (id, dish_id, portions, cooked_at, created_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        ";

        let parameters: Vec<Value> = vec![
            cooking.id.into(),
            cooking.dish_id.into(),
            cooking.portions.into(),
            crate::utils::fmt(cooking.cooked_at).into(),
            crate::utils::fmt(cooking.created_at).into(),
            crate::utils::fmt_opt(cooking.deleted_at).into(),
        ];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn get(&self, uuid: Uuid) -> Result<Option<Cooking>, Box<dyn std::error::Error>> {
        const QUERY: &str = "
            SELECT id, dish_id, portions, cooked_at, created_at, deleted_at
            FROM cookings
            WHERE id = ?1
        ";

        let parameters: Vec<Value> = vec![uuid.into()];

        let row = self
            .connection
            .conn(move |connection| {
                let result = connection.query_row(QUERY, params_from_iter(parameters), |row| {
                    let id: Uuid = row.get(0)?;
                    let dish_id: Uuid = row.get(1)?;
                    let portions: i32 = row.get(2)?;
                    let cooked_at: String = row.get(3)?;
                    let created_at: String = row.get(4)?;
                    let deleted_at: Option<String> = row.get(5)?;

                    Ok((id, dish_id, portions, cooked_at, created_at, deleted_at))
                });

                match result {
                    Ok(tuple) => Ok(Some(tuple)),
                    Err(async_sqlite::rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                    Err(e) => Err(e),
                }
            })
            .await?;

        let Some((id, dish_id, portions, cooked_at, created_at, deleted_at)) = row else {
            return Ok(None);
        };

        Ok(Some(Cooking {
            id,
            dish_id,
            portions,
            cooked_at: crate::utils::parse(&cooked_at)?,
            created_at: crate::utils::parse(&created_at)?,
            deleted_at: crate::utils::parse_opt(deleted_at)?,
        }))
    }

    async fn get_all(&self) -> Result<Vec<Cooking>, Box<dyn std::error::Error>> {
        const QUERY: &str = "
            SELECT id, dish_id, portions, cooked_at, created_at, deleted_at
            FROM cookings
        ";

        let rows = self
            .connection
            .conn(move |connection| {
                let mut stmt = connection.prepare(QUERY)?;
                let iter = stmt.query_map([], |row| {
                    let id: Uuid = row.get(0)?;
                    let dish_id: Uuid = row.get(1)?;
                    let portions: i32 = row.get(2)?;
                    let cooked_at: String = row.get(3)?;
                    let created_at: String = row.get(4)?;
                    let deleted_at: Option<String> = row.get(5)?;

                    Ok((id, dish_id, portions, cooked_at, created_at, deleted_at))
                })?;

                let mut result = Vec::new();
                for row in iter {
                    result.push(row?);
                }
                Ok(result)
            })
            .await?;

        let mut cookings = Vec::with_capacity(rows.len());
        for (id, dish_id, portions, cooked_at, created_at, deleted_at) in rows {
            cookings.push(Cooking {
                id,
                dish_id,
                portions,
                cooked_at: crate::utils::parse(&cooked_at)?,
                created_at: crate::utils::parse(&created_at)?,
                deleted_at: crate::utils::parse_opt(deleted_at)?,
            });
        }

        Ok(cookings)
    }

    async fn remove(&self, uuid: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "DELETE FROM cookings WHERE id = ?1";

        let parameters: Vec<Value> = vec![uuid.into()];

        self.connection
            .conn(move |connection| {
                connection.execute(QUERY, params_from_iter(parameters))?;
                Ok(())
            })
            .await?;

        Ok(())
    }

    async fn update(&self, cooking: &Cooking) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            UPDATE cookings
            SET dish_id = ?1, portions = ?2, cooked_at = ?3,
                created_at = ?4, deleted_at = ?5
            WHERE id = ?6
        ";

        let parameters: Vec<Value> = vec![
            cooking.dish_id.into(),
            cooking.portions.into(),
            crate::utils::fmt(cooking.cooked_at).into(),
            crate::utils::fmt(cooking.created_at).into(),
            crate::utils::fmt_opt(cooking.deleted_at).into(),
            cooking.id.into(),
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
