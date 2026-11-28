use async_sqlite::rusqlite::{
    self, ToSql,
    types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, Value, ValueRef},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::models::value_objects::{
    EntityId, Name, NonNegativeFloat, PositiveInt, RecordLifetime,
};

// --- EntityId ---

impl From<EntityId> for Value {
    fn from(value: EntityId) -> Self {
        value.value().into()
    }
}

impl ToSql for EntityId {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Owned(self.value().into()))
    }
}

impl FromSql for EntityId {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Self::create(Uuid::column_result(value)?)
            .map_err(|error| FromSqlError::Other(Box::new(error)))
    }
}

// --- Name ---

impl From<Name> for Value {
    fn from(value: Name) -> Self {
        Value::Text(value.into_inner())
    }
}

impl ToSql for Name {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Borrowed(ValueRef::Text(
            self.value().as_bytes(),
        )))
    }
}

impl FromSql for Name {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Self::new(String::column_result(value)?)
            .map_err(|error| FromSqlError::Other(Box::new(error)))
    }
}

// --- NonNegativeFloat ---

impl From<NonNegativeFloat> for Value {
    fn from(value: NonNegativeFloat) -> Self {
        Value::Real(value.value() as f64)
    }
}

impl ToSql for NonNegativeFloat {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Owned(Value::Real(self.value() as f64)))
    }
}

impl FromSql for NonNegativeFloat {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Self::new(f32::column_result(value)?)
            .map_err(|error| FromSqlError::Other(Box::new(error)))
    }
}

// --- PositiveInt ---

impl From<PositiveInt> for Value {
    fn from(value: PositiveInt) -> Self {
        Value::Integer(value.value() as i64)
    }
}

impl ToSql for PositiveInt {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Owned(Value::Integer(self.value() as i64)))
    }
}

impl FromSql for PositiveInt {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Self::new(i32::column_result(value)?)
            .map_err(|error| FromSqlError::Other(Box::new(error)))
    }
}

// --- RecordLifetime и даты ---

pub fn parse_offset_datetime(
    row: &rusqlite::Row,
    index: usize,
) -> Result<OffsetDateTime, rusqlite::Error> {
    let text: String = row.get(index)?;
    OffsetDateTime::parse(&text, &Rfc3339).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}

pub fn parse_optional_offset_datetime(
    row: &rusqlite::Row,
    index: usize,
) -> Result<Option<OffsetDateTime>, rusqlite::Error> {
    if matches!(row.get_ref(index)?, ValueRef::Null) {
        return Ok(None);
    }
    parse_offset_datetime(row, index).map(Some)
}

pub fn parse_record_lifetime(
    row: &rusqlite::Row,
    created_at_index: usize,
    updated_at_index: usize,
    deleted_at_index: usize,
) -> Result<RecordLifetime, rusqlite::Error> {
    let created_at = parse_offset_datetime(row, created_at_index)?;
    let updated_at = parse_optional_offset_datetime(row, updated_at_index)?;
    let deleted_at = parse_optional_offset_datetime(row, deleted_at_index)?;

    RecordLifetime::create(created_at, updated_at, deleted_at).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            created_at_index,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}