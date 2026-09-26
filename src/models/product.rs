use time::OffsetDateTime;
use uuid::Uuid;

pub struct Product {
    pub(crate) id: Uuid,
    pub(crate) name: String,
    pub(crate) calories_per_100g: f32,
    pub(crate) weight_grams: f32,
    pub(crate) price_per_kg: f32,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) updated_at: Option<OffsetDateTime>,
    pub(crate) deleted_at: Option<OffsetDateTime>,
}

impl Product {
    pub fn create_new(
        name: String,
        calories_per_100g: f32,
        weight_grams: f32,
        price_per_kg: f32,
    ) -> Self {
        let id = Uuid::new_v4();
        let created_at = OffsetDateTime::now_utc();
        Self {
            id,
            name,
            calories_per_100g,
            weight_grams,
            price_per_kg,
            created_at,
            updated_at: None,
            deleted_at: None,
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
    ) -> Self {
        Self {
            id,
            name,
            calories_per_100g,
            weight_grams,
            price_per_kg,
            created_at,
            updated_at,
            deleted_at,
        }
    }
}
