use time::OffsetDateTime;
use uuid::Uuid;

use super::dish::Dish;

pub struct Recipe {
    pub(crate) id: Uuid,
    pub(crate) dish_id: Uuid,
    pub(crate) cooking_time_min: i32,
    pub(crate) technology: String,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) updated_at: Option<OffsetDateTime>,
    pub(crate) deleted_at: Option<OffsetDateTime>,
}

impl Recipe {
    pub fn create_new(dish: &Dish, cooking_time_min: i32, technology: String) -> Self {
        let id = Uuid::new_v4();
        let created_at = OffsetDateTime::now_utc();
        Self {
            id,
            dish_id: dish.id,
            cooking_time_min,
            technology,
            created_at,
            updated_at: None,
            deleted_at: None,
        }
    }

    pub fn create(
        id: Uuid,
        dish: &Dish,
        cooking_time_min: i32,
        technology: String,
        created_at: OffsetDateTime,
        updated_at: Option<OffsetDateTime>,
        deleted_at: Option<OffsetDateTime>,
    ) -> Self {
        Self {
            id,
            dish_id: dish.id,
            cooking_time_min,
            technology,
            created_at,
            updated_at,
            deleted_at,
        }
    }
}
