use std::path::PathBuf;

use async_sqlite::rusqlite::{
    params_from_iter,
    types::{ToSql, ToSqlOutput, Value, ValueRef},
};
use async_sqlite::{JournalMode, Pool, PoolBuilder};
use uuid::Uuid;

use crate::contracts::cooking_contract::CookingsStorage;
use crate::contracts::specification::SqlSpecification;
use crate::models::cooking::Cooking;
use crate::models::value_objects::{EntityId, PositiveInt, RecordLifetime};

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

impl CookingsStorage for CookingsSqliteStorage {
    async fn add(&self, cooking: Cooking) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            INSERT INTO cookings (id, dish_id, portions, cooked_at, created_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        ";

        let parameters: Vec<Value> = vec![
            to_sql_value(&cooking.id),
            to_sql_value(&cooking.dish_id),
            to_sql_value(&cooking.portions),
            crate::utils::fmt(cooking.cooked_at).into(),
            crate::utils::fmt(cooking.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(cooking.record_lifetime.deleted_at).into(),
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
                    let id: EntityId = row.get(0)?;
                    let dish_id: EntityId = row.get(1)?;
                    let portions: PositiveInt = row.get(2)?;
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

        let record_lifetime = RecordLifetime::create(
            crate::utils::parse(&created_at)?,
            None,
            crate::utils::parse_opt(deleted_at)?,
        )?;

        Ok(Some(Cooking {
            id,
            dish_id,
            portions,
            cooked_at: crate::utils::parse(&cooked_at)?,
            record_lifetime,
        }))
    }

    async fn find_by_spec<S: SqlSpecification>(
        &self,
        spec: &S,
    ) -> Result<Vec<Cooking>, Box<dyn std::error::Error>> {
        let (where_clause, parameters) = spec.to_sql_where();
        let query = format!(
            "SELECT id, dish_id, portions, cooked_at, created_at, deleted_at
             FROM cookings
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
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, Option<String>>(5)?,
                    ))
                })?;

                let mut items = Vec::new();
                for item in mapped {
                    items.push(item?);
                }
                Ok(items)
            })
            .await?;

        let mut cookings = Vec::with_capacity(rows.len());
        for (id, dish_id, portions, cooked_at, created_at, deleted_at) in rows {
            let record_lifetime = RecordLifetime::create(
                crate::utils::parse(&created_at)?,
                None,
                crate::utils::parse_opt(deleted_at)?,
            )?;

            cookings.push(Cooking {
                id,
                dish_id,
                portions,
                cooked_at: crate::utils::parse(&cooked_at)?,
                record_lifetime,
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
            to_sql_value(&cooking.dish_id),
            to_sql_value(&cooking.portions),
            crate::utils::fmt(cooking.cooked_at).into(),
            crate::utils::fmt(cooking.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(cooking.record_lifetime.deleted_at).into(),
            to_sql_value(&cooking.id),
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
