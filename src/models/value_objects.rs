use time::{macros::datetime, OffsetDateTime};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityId(Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum EntityIdError {
    #[error("validation.id_empty")]
    EmptyId,
    #[error("validation.id_invalid")]
    InvalidId,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordLifetime {
    pub(crate) created_at: OffsetDateTime,
    pub(crate) updated_at: Option<OffsetDateTime>,
    pub(crate) deleted_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RecordLifetimeError {
    #[error("validation.updated_before_created")]
    UpdatedBeforeCreated,
    #[error("validation.deleted_before_created")]
    DeletedBeforeCreated,
    #[error("validation.datetime_out_of_range")]
    DateTimeOutOfRange,
}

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

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    #[error("validation.name_empty")]
    NameIsEmpty,
    #[error("validation.name_too_long")]
    NameTooLong,
    #[error("validation.name_exceeds_max_length")]
    NameExceedsMaxLength,
    #[error("validation.name_less_than_min_length")]
    NameLessThanMinLength,
}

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NonNegativeFloat(f32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FloatValueError {
    #[error("validation.negative_value")]
    NegativeValue,
    #[error("validation.not_a_number")]
    NotANumber,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositiveInt(i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum IntValueError {
    #[error("validation.must_be_positive")]
    MustBePositive,
}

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