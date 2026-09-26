use time::OffsetDateTime;
use uuid::Uuid;

use super::dish::Dish;

pub struct Cooking {
    pub(crate) id: Uuid,
    pub(crate) dish_id: Uuid,
    pub(crate) portions: i32,
    pub(crate) cooked_at: OffsetDateTime,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) deleted_at: Option<OffsetDateTime>,
}

impl Cooking {
    pub fn create_new(dish: &Dish, portions: i32, cooked_at: OffsetDateTime) -> Self {
        let id = Uuid::new_v4();
        let created_at = OffsetDateTime::now_utc();
        Self {
            id,
            dish_id: dish.id,
            portions,
            cooked_at,
            created_at,
            deleted_at: None,
        }
    }

    pub fn create(
        id: Uuid,
        dish: &Dish,
        portions: i32,
        cooked_at: OffsetDateTime,
        created_at: OffsetDateTime,
        deleted_at: Option<OffsetDateTime>,
    ) -> Self {
        Self {
            id,
            dish_id: dish.id,
            portions,
            cooked_at,
            created_at,
            deleted_at,
        }
    }
}
