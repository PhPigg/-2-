use std::fmt;

use async_sqlite::rusqlite::{
    types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef},
    Result as SqliteResult,
};
use time::{macros::datetime, OffsetDateTime};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityId(Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityIdError {
    EmptyId,
    InvalidId,
}

impl EntityIdError {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntityIdError::EmptyId => "ID cannot be empty",
            EntityIdError::InvalidId => "Invalid ID format",
        }
    }
}

impl fmt::Display for EntityIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::error::Error for EntityIdError {}

impl EntityId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn create(id: Uuid) -> Result<Self, EntityIdError> {
        if id.is_nil() {
            return Err(EntityIdError::EmptyId);
        }

        if id.get_variant() != uuid::Variant::RFC4122
            || id.get_version() != Some(uuid::Version::Random)
        {
            return Err(EntityIdError::InvalidId);
        }

        Ok(Self(id))
    }

    pub fn value(&self) -> Uuid {
        self.0
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new()
    }
}

impl ToSql for EntityId {
    fn to_sql(&self) -> SqliteResult<ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl FromSql for EntityId {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let uuid = Uuid::column_result(value)?;
        EntityId::create(uuid).map_err(|e| FromSqlError::Other(Box::new(e)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordLifetime {
    pub(crate) created_at: OffsetDateTime,
    pub(crate) updated_at: Option<OffsetDateTime>,
    pub(crate) deleted_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordLifetimeError {
    UpdatedBeforeCreated,
    DeletedBeforeCreated,
    DateTimeOutOfRange,
}

impl RecordLifetimeError {
    pub fn as_str(&self) -> &'static str {
        match self {
            RecordLifetimeError::UpdatedBeforeCreated => {
                "Updated date cannot be before created date"
            }
            RecordLifetimeError::DeletedBeforeCreated => {
                "Deleted date cannot be before created date"
            }
            RecordLifetimeError::DateTimeOutOfRange => "Date and time is out of valid range",
        }
    }
}

impl fmt::Display for RecordLifetimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::error::Error for RecordLifetimeError {}

impl RecordLifetime {
    pub fn new() -> Self {
        Self {
            created_at: OffsetDateTime::now_utc(),
            updated_at: None,
            deleted_at: None,
        }
    }

    pub fn create(
        created_at: OffsetDateTime,
        updated_at: Option<OffsetDateTime>,
        deleted_at: Option<OffsetDateTime>,
    ) -> Result<Self, RecordLifetimeError> {
        let max_valid_datetime = datetime!(2060-01-01 00:00:00 UTC);
        let min_valid_datetime = datetime!(2000-01-01 00:00:00 UTC);

        if let Some(updated_at) = updated_at {
            if updated_at < created_at {
                return Err(RecordLifetimeError::UpdatedBeforeCreated);
            }
        }

        if let Some(deleted_at) = deleted_at {
            if deleted_at < created_at {
                return Err(RecordLifetimeError::DeletedBeforeCreated);
            }
        }

        if created_at < min_valid_datetime || created_at > max_valid_datetime {
            return Err(RecordLifetimeError::DateTimeOutOfRange);
        }

        if let Some(updated_at) = updated_at {
            if updated_at < min_valid_datetime || updated_at > max_valid_datetime {
                return Err(RecordLifetimeError::DateTimeOutOfRange);
            }
        }

        if let Some(deleted_at) = deleted_at {
            if deleted_at < min_valid_datetime || deleted_at > max_valid_datetime {
                return Err(RecordLifetimeError::DateTimeOutOfRange);
            }
        }

        Ok(RecordLifetime {
            created_at,
            updated_at,
            deleted_at,
        })
    }

    pub fn mark_updated(&mut self) {
        self.updated_at = Some(OffsetDateTime::now_utc());
    }
}

impl Default for RecordLifetime {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameError {
    NameIsEmpty,
    NameTooLong,
    NameExceedsMaxLength,
    NameLessThanMinLength,
}

impl NameError {
    pub fn as_str(&self) -> &'static str {
        match self {
            NameError::NameIsEmpty => "Name is empty",
            NameError::NameTooLong => "Name is too long",
            NameError::NameExceedsMaxLength => "Name exceeds max length",
            NameError::NameLessThanMinLength => "Name is less than min length",
        }
    }
}

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::error::Error for NameError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatOptions {
    Trim,
    FirstLetterToUpper,
}

impl Name {
    #[doc = "Создаёт новое непустое имя"]
    pub fn new(value: String) -> Result<Self, NameError> {
        if value.trim().is_empty() {
            return Err(NameError::NameIsEmpty);
        }
        Ok(Name(value))
    }

    #[doc = "Создаёт новое непустое имя с применением форматирования"]
    pub fn new_with_format(value: String, options: Vec<FormatOptions>) -> Result<Self, NameError> {
        let mut formatted_value = value.clone();
        for option in options {
            match option {
                FormatOptions::Trim => {
                    formatted_value = Self::trim_value(&formatted_value);
                }
                FormatOptions::FirstLetterToUpper => {
                    formatted_value = Self::first_letter_to_upper(&formatted_value);
                }
            }
        }
        Name::new(formatted_value)
    }

    #[doc = "Создаёт новое непустое имя с применением форматирования и проверкой длины"]
    pub fn new_with_format_and_length_check(
        value: String,
        options: Vec<FormatOptions>,
        min_length: usize,
        max_length: usize,
    ) -> Result<Self, NameError> {
        let mut formatted_value = value.clone();
        for option in options {
            match option {
                FormatOptions::Trim => {
                    formatted_value = Self::trim_value(&formatted_value);
                }
                FormatOptions::FirstLetterToUpper => {
                    formatted_value = Self::first_letter_to_upper(&formatted_value);
                }
            }
        }
        Self::new_with_length_check(formatted_value, min_length, max_length)
    }

    #[doc = "Создаёт новое непустое имя с проверкой длины"]
    pub fn new_with_length_check(
        value: String,
        min_length: usize,
        max_length: usize,
    ) -> Result<Self, NameError> {
        if value.chars().count() < min_length {
            return Err(NameError::NameLessThanMinLength);
        }
        if value.chars().count() > max_length {
            return Err(NameError::NameExceedsMaxLength);
        }
        Name::new(value)
    }

    pub fn value(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }

    fn trim_value(value: &str) -> String {
        value.trim().to_string()
    }

    fn first_letter_to_upper(value: &str) -> String {
        if let Some(first_char) = value.chars().next() {
            return first_char.to_uppercase().collect::<String>() + &value[first_char.len_utf8()..];
        }
        value.to_string()
    }
}

impl ToSql for Name {
    fn to_sql(&self) -> SqliteResult<ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl FromSql for Name {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let text = String::column_result(value)?;
        Name::new(text).map_err(|e| FromSqlError::Other(Box::new(e)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NonNegativeFloat(f32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatValueError {
    NegativeValue,
    NotANumber,
}

impl FloatValueError {
    pub fn as_str(&self) -> &'static str {
        match self {
            FloatValueError::NegativeValue => "Value cannot be negative",
            FloatValueError::NotANumber => "Value must be a finite number",
        }
    }
}

impl fmt::Display for FloatValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::error::Error for FloatValueError {}

impl NonNegativeFloat {
    pub fn new(value: f32) -> Result<Self, FloatValueError> {
        if !value.is_finite() {
            return Err(FloatValueError::NotANumber);
        }
        if value < 0.0 {
            return Err(FloatValueError::NegativeValue);
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> f32 {
        self.0
    }
}

impl ToSql for NonNegativeFloat {
    fn to_sql(&self) -> SqliteResult<ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl FromSql for NonNegativeFloat {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let num = f32::column_result(value)?;
        NonNegativeFloat::new(num).map_err(|e| FromSqlError::Other(Box::new(e)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositiveInt(i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntValueError {
    MustBePositive,
}

impl IntValueError {
    pub fn as_str(&self) -> &'static str {
        match self {
            IntValueError::MustBePositive => "Value must be greater than zero",
        }
    }
}
impl fmt::Display for IntValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
impl std::error::Error for IntValueError {}
impl PositiveInt {
    pub fn new(value: i32) -> Result<Self, IntValueError> {
        if value <= 0 {
            return Err(IntValueError::MustBePositive);
        }
        Ok(Self(value))
    }
    pub fn value(&self) -> i32 {
        self.0
    }
}
impl ToSql for PositiveInt {
    fn to_sql(&self) -> SqliteResult<ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}
impl FromSql for PositiveInt {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let num = i32::column_result(value)?;
        PositiveInt::new(num).map_err(|e| FromSqlError::Other(Box::new(e)))
    }
}
