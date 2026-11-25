use std::path::PathBuf;

use async_sqlite::rusqlite::{
    params_from_iter,
    types::{ToSql, ToSqlOutput, Value, ValueRef},
};
use async_sqlite::{JournalMode, Pool, PoolBuilder};
use uuid::Uuid;

use crate::contracts::dish_contract::DishesStorage;
use crate::contracts::specification::SqlSpecification;
use crate::models::dish::Dish;
use crate::models::value_objects::{EntityId, Name, NonNegativeFloat, RecordLifetime};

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

impl DishesStorage for DishesSqliteStorage {
    async fn add(&self, dish: Dish) -> Result<(), Box<dyn std::error::Error>> {
        const QUERY: &str = "
            INSERT INTO dishes (id, name, kind, output_grams, image, created_at, updated_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        ";

        let parameters: Vec<Value> = vec![
            to_sql_value(&dish.id),
            to_sql_value(&dish.name),
            to_sql_value(&dish.kind),
            to_sql_value(&dish.output_grams),
            to_sql_value(&dish.image),
            crate::utils::fmt(dish.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(dish.record_lifetime.updated_at).into(),
            crate::utils::fmt_opt(dish.record_lifetime.deleted_at).into(),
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
                    let id: EntityId = row.get(0)?;
                    let name: Name = row.get(1)?;
                    let kind: Name = row.get(2)?;
                    let output_grams: NonNegativeFloat = row.get(3)?;
                    let image: Option<Name> = row.get(4)?;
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

        let record_lifetime = RecordLifetime::create(
            crate::utils::parse(&created_at)?,
            crate::utils::parse_opt(updated_at)?,
            crate::utils::parse_opt(deleted_at)?,
        )?;

        Ok(Some(Dish {
            id,
            name,
            kind,
            output_grams,
            image,
            record_lifetime,
        }))
    }

    async fn find_by_spec<S: SqlSpecification>(
        &self,
        spec: &S,
    ) -> Result<Vec<Dish>, Box<dyn std::error::Error>> {
        let (where_clause, parameters) = spec.to_sql_where();
        let query = format!(
            "SELECT id, name, kind, output_grams, image, created_at, updated_at, deleted_at
             FROM dishes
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
                        row.get::<_, Name>(2)?,
                        row.get::<_, NonNegativeFloat>(3)?,
                        row.get::<_, Option<Name>>(4)?,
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

        let mut dishes = Vec::with_capacity(rows.len());
        for (id, name, kind, output_grams, image, created_at, updated_at, deleted_at) in rows {
            let record_lifetime = RecordLifetime::create(
                crate::utils::parse(&created_at)?,
                crate::utils::parse_opt(updated_at)?,
                crate::utils::parse_opt(deleted_at)?,
            )?;

            dishes.push(Dish {
                id,
                name,
                kind,
                output_grams,
                image,
                record_lifetime,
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
            to_sql_value(&dish.name),
            to_sql_value(&dish.kind),
            to_sql_value(&dish.output_grams),
            to_sql_value(&dish.image),
            crate::utils::fmt(dish.record_lifetime.created_at).into(),
            crate::utils::fmt_opt(dish.record_lifetime.updated_at).into(),
            crate::utils::fmt_opt(dish.record_lifetime.deleted_at).into(),
            to_sql_value(&dish.id),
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
