use time::OffsetDateTime;
use uuid::Uuid;

pub struct Dish {
    pub(crate) id: Uuid,
    pub(crate) name: String,
    pub(crate) kind: String,
    pub(crate) output_grams: f32,
    pub(crate) image: Option<String>,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) updated_at: Option<OffsetDateTime>,
    pub(crate) deleted_at: Option<OffsetDateTime>,
}

impl Dish {
    pub fn create_new(
        name: String,
        kind: String,
        output_grams: f32,
        image: Option<String>,
    ) -> Self {
        let id = Uuid::new_v4();
        let created_at = OffsetDateTime::now_utc();
        Self {
            id,
            name,
            kind,
            output_grams,
            image,
            created_at,
            updated_at: None,
            deleted_at: None,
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
    ) -> Self {
        Self {
            id,
            name,
            kind,
            output_grams,
            image,
            created_at,
            updated_at,
            deleted_at,
        }
    }
}
