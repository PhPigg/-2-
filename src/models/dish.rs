use std::fmt;
use time::OffsetDateTime;
use uuid::Uuid;

use super::value_objects::{
    EntityId, EntityIdError, FloatValueError, FormatOptions, Name, NameError, NonNegativeFloat,
    RecordLifetime, RecordLifetimeError,
};

#[derive(Debug, Clone, PartialEq)]
pub enum DishError {
    IdError(EntityIdError),
    NameError(NameError),
    FloatError(FloatValueError),
    RecordLifetimeError(RecordLifetimeError),
}

impl fmt::Display for DishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DishError::IdError(e) => write!(f, "Dish ID error: {}", e),
            DishError::NameError(e) => write!(f, "Dish text field error: {}", e),
            DishError::FloatError(e) => write!(f, "Dish numeric value error: {}", e),
            DishError::RecordLifetimeError(e) => write!(f, "Dish lifetime error: {}", e),
        }
    }
}

impl std::error::Error for DishError {}

impl From<EntityIdError> for DishError {
    fn from(err: EntityIdError) -> Self {
        DishError::IdError(err)
    }
}

impl From<NameError> for DishError {
    fn from(err: NameError) -> Self {
        DishError::NameError(err)
    }
}

impl From<FloatValueError> for DishError {
    fn from(err: FloatValueError) -> Self {
        DishError::FloatError(err)
    }
}

impl From<RecordLifetimeError> for DishError {
    fn from(err: RecordLifetimeError) -> Self {
        DishError::RecordLifetimeError(err)
    }
}

pub struct Dish {
    pub(crate) id: EntityId,
    pub(crate) name: Name,
    pub(crate) kind: Name,
    pub(crate) output_grams: NonNegativeFloat,
    pub(crate) image: Option<Name>,
    pub(crate) record_lifetime: RecordLifetime,
}

impl Dish {
    pub fn create_new(
        name: Name,
        kind: Name,
        output_grams: NonNegativeFloat,
        image: Option<Name>,
    ) -> Self {
        Self {
            id: EntityId::new(),
            name,
            kind,
            output_grams,
            image,
            record_lifetime: RecordLifetime::new(),
        }
    }

    pub fn create(
        id: Uuid,
        name: String,
        kind: String,
        output_grams: f32,
        image: Option<String>,
        created_at: OffsetDateTime,
        updated_at: Option<OffsetDateTime>,
        deleted_at: Option<OffsetDateTime>,
    ) -> Result<Self, DishError> {
        let id = EntityId::create(id)?;
        let name = Name::new_with_format(name, vec![FormatOptions::Trim])?;
        let kind = Name::new_with_format(kind, vec![FormatOptions::Trim])?;
        let output_grams = NonNegativeFloat::new(output_grams)?;
        let image = match image {
            Some(img) => Some(Name::new_with_format(img, vec![FormatOptions::Trim])?),
            None => None,
        };
        let record_lifetime = RecordLifetime::create(created_at, updated_at, deleted_at)?;

        Ok(Self {
            id,
            name,
            kind,
            output_grams,
            image,
            record_lifetime,
        })
    }
}
