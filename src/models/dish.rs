use time::OffsetDateTime;
use uuid::Uuid;

use super::value_objects::{
    EntityId, EntityIdError, FloatValueError, FormatOptions, Name, NameError, NonNegativeFloat,
    RecordLifetime, RecordLifetimeError,
};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum DishError {
    #[error("Dish ID error: {0}")]
    IdError(#[from] EntityIdError),
    #[error("Dish text field error: {0}")]
    NameError(#[from] NameError),
    #[error("Dish numeric value error: {0}")]
    FloatError(#[from] FloatValueError),
    #[error("Dish lifetime error: {0}")]
    RecordLifetimeError(#[from] RecordLifetimeError),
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