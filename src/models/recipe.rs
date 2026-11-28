use time::OffsetDateTime;
use uuid::Uuid;

use super::dish::Dish;
use super::value_objects::{
    EntityId, EntityIdError, FormatOptions, IntValueError, Name, NameError, PositiveInt,
    RecordLifetime, RecordLifetimeError,
};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RecipeError {
    #[error("Recipe ID error: {0}")]
    IdError(#[from] EntityIdError),
    #[error("Recipe numeric value error: {0}")]
    IntError(#[from] IntValueError),
    #[error("Recipe technology error: {0}")]
    NameError(#[from] NameError),
    #[error("Recipe lifetime error: {0}")]
    RecordLifetimeError(#[from] RecordLifetimeError),
}

pub struct Recipe {
    pub(crate) id: EntityId,
    pub(crate) dish_id: EntityId,
    pub(crate) cooking_time_min: PositiveInt,
    pub(crate) technology: Name,
    pub(crate) record_lifetime: RecordLifetime,
}

impl Recipe {
    pub fn create_new(dish: &Dish, cooking_time_min: PositiveInt, technology: Name) -> Self {
        Self {
            id: EntityId::new(),
            dish_id: dish.id,
            cooking_time_min,
            technology,
            record_lifetime: RecordLifetime::new(),
        }
    }

    pub fn create(
        id: Uuid,
        dish_id: Uuid,
        cooking_time_min: i32,
        technology: String,
        created_at: OffsetDateTime,
        updated_at: Option<OffsetDateTime>,
        deleted_at: Option<OffsetDateTime>,
    ) -> Result<Self, RecipeError> {
        let id = EntityId::create(id)?;
        let dish_id = EntityId::create(dish_id)?;
        let cooking_time_min = PositiveInt::new(cooking_time_min)?;
        let technology = Name::new_with_format(technology, vec![FormatOptions::Trim])?;
        let record_lifetime = RecordLifetime::create(created_at, updated_at, deleted_at)?;

        Ok(Self {
            id,
            dish_id,
            cooking_time_min,
            technology,
            record_lifetime,
        })
    }
}