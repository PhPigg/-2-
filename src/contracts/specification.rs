use async_sqlite::rusqlite::types::{ToSql, ToSqlOutput, Value, ValueRef};

use crate::models::value_objects::{EntityId, Name};

pub trait SqlSpecification {
    fn to_sql_where(&self) -> (String, Vec<Value>);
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

pub struct ProductByNameSpec {
    pub name: Name,
}

impl SqlSpecification for ProductByNameSpec {
    fn to_sql_where(&self) -> (String, Vec<Value>) {
        (
            "name = ?1 AND deleted_at IS NULL".to_string(),
            vec![to_sql_value(&self.name)],
        )
    }
}

pub struct DishByNameSpec {
    pub name: Name,
}

impl SqlSpecification for DishByNameSpec {
    fn to_sql_where(&self) -> (String, Vec<Value>) {
        (
            "name = ?1 AND deleted_at IS NULL".to_string(),
            vec![to_sql_value(&self.name)],
        )
    }
}

pub struct RecipeByDishIdSpec {
    pub dish_id: EntityId,
}

impl SqlSpecification for RecipeByDishIdSpec {
    fn to_sql_where(&self) -> (String, Vec<Value>) {
        (
            "dish_id = ?1 AND deleted_at IS NULL".to_string(),
            vec![to_sql_value(&self.dish_id)],
        )
    }
}

pub struct CookingByDishIdSpec {
    pub dish_id: EntityId,
}

impl SqlSpecification for CookingByDishIdSpec {
    fn to_sql_where(&self) -> (String, Vec<Value>) {
        (
            "dish_id = ?1 AND deleted_at IS NULL".to_string(),
            vec![to_sql_value(&self.dish_id)],
        )
    }
}
