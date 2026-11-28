use time::OffsetDateTime;
use uuid::Uuid;

use super::dish::Dish;
use super::value_objects::{
    EntityId, EntityIdError, IntValueError, PositiveInt, RecordLifetime, RecordLifetimeError,
};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CookingError {
    #[error("Cooking ID error: {0}")]
    IdError(#[from] EntityIdError),
    #[error("Cooking portions error: {0}")]
    IntError(#[from] IntValueError),
    #[error("Cooking lifetime error: {0}")]
    RecordLifetimeError(#[from] RecordLifetimeError),
}

pub struct Cooking {
    pub(crate) id: EntityId,
    pub(crate) dish_id: EntityId,
    pub(crate) portions: PositiveInt,
    pub(crate) cooked_at: OffsetDateTime,
    pub(crate) record_lifetime: RecordLifetime,
}

impl Cooking {
    pub fn create_new(dish: &Dish, portions: PositiveInt, cooked_at: OffsetDateTime) -> Self {
        Self {
            id: EntityId::new(),
            dish_id: dish.id,
            portions,
            cooked_at,
            record_lifetime: RecordLifetime::new(),
        }
    }

    pub fn create(
        id: Uuid,
        dish_id: Uuid,
        portions: i32,
        cooked_at: OffsetDateTime,
        created_at: OffsetDateTime,
        deleted_at: Option<OffsetDateTime>,
    ) -> Result<Self, CookingError> {
        let id = EntityId::create(id)?;
        let dish_id = EntityId::create(dish_id)?;
        let portions = PositiveInt::new(portions)?;
        let record_lifetime = RecordLifetime::create(created_at, None, deleted_at)?;

        Ok(Self {
            id,
            dish_id,
            portions,
            cooked_at,
            record_lifetime,
        })
    }
}