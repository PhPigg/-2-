use time::OffsetDateTime;
use uuid::Uuid;

use super::value_objects::{
    EntityId, EntityIdError, FloatValueError, FormatOptions, Name, NameError, NonNegativeFloat,
    RecordLifetime, RecordLifetimeError,
};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ProductError {
    #[error("Product ID error: {0}")]
    IdError(#[from] EntityIdError),
    #[error("Product name error: {0}")]
    NameError(#[from] NameError),
    #[error("Product numeric value error: {0}")]
    FloatError(#[from] FloatValueError),
    #[error("Product lifetime error: {0}")]
    RecordLifetimeError(#[from] RecordLifetimeError),
}

pub struct Product {
    pub(crate) id: EntityId,
    pub(crate) name: Name,
    pub(crate) calories_per_100g: NonNegativeFloat,
    pub(crate) weight_grams: NonNegativeFloat,
    pub(crate) price_per_kg: NonNegativeFloat,
    pub(crate) record_lifetime: RecordLifetime,
}

impl Product {
    pub fn create_new(
        name: Name,
        calories_per_100g: NonNegativeFloat,
        weight_grams: NonNegativeFloat,
        price_per_kg: NonNegativeFloat,
    ) -> Self {
        Self {
            id: EntityId::new(),
            name,
            calories_per_100g,
            weight_grams,
            price_per_kg,
            record_lifetime: RecordLifetime::new(),
        }
    }

    pub fn create(
        id: Uuid,
        name: String,
        calories_per_100g: f32,
        weight_grams: f32,
        price_per_kg: f32,
        created_at: OffsetDateTime,
        updated_at: Option<OffsetDateTime>,
        deleted_at: Option<OffsetDateTime>,
    ) -> Result<Self, ProductError> {
        let id = EntityId::create(id)?;
        let name = Name::new_with_format(name, vec![FormatOptions::Trim])?;
        let calories_per_100g = NonNegativeFloat::new(calories_per_100g)?;
        let weight_grams = NonNegativeFloat::new(weight_grams)?;
        let price_per_kg = NonNegativeFloat::new(price_per_kg)?;
        let record_lifetime = RecordLifetime::create(created_at, updated_at, deleted_at)?;

        Ok(Self {
            id,
            name,
            calories_per_100g,
            weight_grams,
            price_per_kg,
            record_lifetime,
        })
    }
}