use ohkami::{
    claw::{Json, Path},
    fang::Context,
    Response,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    contracts::{
        cooking_contract::CookingsStorage,
        dish_contract::DishesStorage,
        recipe_contract::RecipesStorage,
        specification::{CookingSpecification, DishSpecification, RecipeSpecification},
    },
    http::{Envelope, RequestContext},
    models::{
        cooking::Cooking,
        value_objects::{EntityId, PositiveInt},
    },
};

#[derive(Deserialize)]
pub struct AddCookingPayload {
    pub dish_id: String,
    pub portions: i32,
}

#[derive(Deserialize)]
pub struct UpdateCookingPayload {
    pub portions: i32,
}

#[derive(Serialize)]
pub struct CookingResponse {
    pub id: String,
    pub dish_id: String,
    pub portions: i32,
    pub cooked_at: String,
}

impl From<&Cooking> for CookingResponse {
    fn from(cooking: &Cooking) -> Self {
        Self {
            id: cooking.id.value().to_string(),
            dish_id: cooking.dish_id.value().to_string(),
            portions: cooking.portions.value(),
            cooked_at: crate::utils::fmt(cooking.cooked_at),
        }
    }
}

pub async fn add_cooking(
    Json(payload): Json<AddCookingPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(dish_uuid) = Uuid::parse_str(&payload.dish_id) else {
        return Envelope::bad_request("invalid dish id");
    };
    let Ok(dish_id) = EntityId::create(dish_uuid) else {
        return Envelope::bad_request("invalid dish id");
    };

    let portions = match PositiveInt::new(payload.portions) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let dish = match context
        .dishes_storage
        .get(DishSpecification::new().with_id(dish_id))
        .await
    {
        Ok(Some(dish)) => dish,
        Ok(None) => return Envelope::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to find dish for cooking: {error}");
            return Envelope::internal_error(error.to_string());
        }
    };

    let recipe_spec = RecipeSpecification::new().with_dish_id(dish.id);
    match context.recipes_storage.get(recipe_spec).await {
        Ok(None) => {
            return Envelope::bad_request("cannot cook a dish without a recipe");
        }
        Err(error) => {
            eprintln!("Failed to check recipe for cooking: {error}");
            return Envelope::internal_error(error.to_string());
        }
        Ok(Some(_)) => {}
    }

    let cooking = Cooking::create_new(&dish, portions, OffsetDateTime::now_utc());
    let response_body = CookingResponse::from(&cooking);

    match context.cookings_storage.add(cooking).await {
        Ok(()) => Envelope::created(response_body),
        Err(error) => {
            eprintln!("Failed to add cooking: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn get_cooking(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid cooking id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid cooking id");
    };

    match context
        .cookings_storage
        .get(CookingSpecification::new().with_id(entity_id))
        .await
    {
        Ok(Some(cooking)) => Envelope::ok(CookingResponse::from(&cooking)),
        Ok(None) => Envelope::not_found("cooking not found"),
        Err(error) => {
            eprintln!("Failed to get cooking: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn update_cooking(
    Path(id): Path<&str>,
    Json(payload): Json<UpdateCookingPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid cooking id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid cooking id");
    };

    let portions = match PositiveInt::new(payload.portions) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let mut cooking = match context
        .cookings_storage
        .get(CookingSpecification::new().with_id(entity_id))
        .await
    {
        Ok(Some(cooking)) => cooking,
        Ok(None) => return Envelope::not_found("cooking not found"),
        Err(error) => {
            eprintln!("Failed to get cooking for update: {error}");
            return Envelope::internal_error(error.to_string());
        }
    };

    cooking.portions = portions;

    match context.cookings_storage.update(&cooking).await {
        Ok(()) => Envelope::ok(CookingResponse::from(&cooking)),
        Err(error) => {
            eprintln!("Failed to update cooking: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn remove_cooking(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid cooking id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid cooking id");
    };

    match context
        .cookings_storage
        .get(CookingSpecification::new().with_id(entity_id))
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return Envelope::not_found("cooking not found"),
        Err(error) => {
            eprintln!("Failed to check cooking before delete: {error}");
            return Envelope::internal_error(error.to_string());
        }
    }

    match context.cookings_storage.remove(uuid).await {
        Ok(()) => Envelope::ok("cooking deleted"),
        Err(error) => {
            eprintln!("Failed to remove cooking: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}