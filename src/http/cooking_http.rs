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
        cooking_contract::CookingsStorage, dish_contract::DishesStorage,
        recipe_contract::RecipesStorage, specification::RecipeByDishIdSpec,
    },
    http::{Envelope, RequestContext},
    models::{cooking::Cooking, value_objects::PositiveInt},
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
    let Ok(dish_id) = Uuid::parse_str(&payload.dish_id) else {
        return Envelope::bad_request("invalid dish id");
    };

    let portions = match PositiveInt::new(payload.portions) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.as_str()),
    };

    let dish = match context.dishes_storage.get(dish_id).await {
        Ok(Some(dish)) => dish,
        Ok(None) => return Envelope::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to find dish for cooking: {error}");
            return Envelope::internal_error();
        }
    };

    let recipe_spec = RecipeByDishIdSpec { dish_id: dish.id };
    match context.recipes_storage.find_by_spec(&recipe_spec).await {
        Ok(recipes) if recipes.is_empty() => {
            return Envelope::bad_request("cannot cook a dish without a recipe");
        }
        Err(error) => {
            eprintln!("Failed to check recipe for cooking: {error}");
            return Envelope::internal_error();
        }
        _ => {}
    }

    let cooking = Cooking::create_new(&dish, portions, OffsetDateTime::now_utc());
    let response_body = CookingResponse::from(&cooking);

    match context.cookings_storage.add(cooking).await {
        Ok(()) => Envelope::created(response_body),
        Err(error) => {
            eprintln!("Failed to add cooking: {error}");
            Envelope::internal_error()
        }
    }
}

pub async fn get_cooking(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid cooking id");
    };

    match context.cookings_storage.get(id).await {
        Ok(Some(cooking)) => Envelope::ok(CookingResponse::from(&cooking)),
        Ok(None) => Envelope::not_found("cooking not found"),
        Err(error) => {
            eprintln!("Failed to get cooking: {error}");
            Envelope::internal_error()
        }
    }
}

pub async fn update_cooking(
    Path(id): Path<&str>,
    Json(payload): Json<UpdateCookingPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid cooking id");
    };

    let portions = match PositiveInt::new(payload.portions) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.as_str()),
    };

    let mut cooking = match context.cookings_storage.get(id).await {
        Ok(Some(cooking)) => cooking,
        Ok(None) => return Envelope::not_found("cooking not found"),
        Err(error) => {
            eprintln!("Failed to get cooking for update: {error}");
            return Envelope::internal_error();
        }
    };

    cooking.portions = portions;

    match context.cookings_storage.update(&cooking).await {
        Ok(()) => Envelope::ok(CookingResponse::from(&cooking)),
        Err(error) => {
            eprintln!("Failed to update cooking: {error}");
            Envelope::internal_error()
        }
    }
}

pub async fn remove_cooking(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid cooking id");
    };

    match context.cookings_storage.get(id).await {
        Ok(Some(_)) => {}
        Ok(None) => return Envelope::not_found("cooking not found"),
        Err(error) => {
            eprintln!("Failed to check cooking before delete: {error}");
            return Envelope::internal_error();
        }
    }

    match context.cookings_storage.remove(id).await {
        Ok(()) => Envelope::ok("cooking deleted"),
        Err(error) => {
            eprintln!("Failed to remove cooking: {error}");
            Envelope::internal_error()
        }
    }
}
