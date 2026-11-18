use ohkami::{
    claw::{Json, Path},
    fang::Context,
    Response,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    contracts::dish_contract::DishesStorage,
    http::{ErrorResponse, RequestContext},
    models::dish::Dish,
};

#[derive(Deserialize)]
pub struct AddDishPayload {
    pub name: String,
    pub kind: String,
    pub output_grams: f32,
    pub image: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateDishPayload {
    pub name: String,
    pub kind: String,
    pub output_grams: f32,
    pub image: Option<String>,
}

#[derive(Serialize)]
pub struct DishResponse {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub output_grams: f32,
    pub image: Option<String>,
}

impl From<&Dish> for DishResponse {
    fn from(dish: &Dish) -> Self {
        Self {
            id: dish.id.to_string(),
            name: dish.name.clone(),
            kind: dish.kind.clone(),
            output_grams: dish.output_grams,
            image: dish.image.clone(),
        }
    }
}

pub async fn add_dish(
    Json(payload): Json<AddDishPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let dish = Dish::create_new(
        payload.name,
        payload.kind,
        payload.output_grams,
        payload.image,
    );
    let response_body = DishResponse::from(&dish);

    match context.dishes_storage.add(dish).await {
        Ok(()) => Response::Created().with_json(response_body),
        Err(error) => {
            eprintln!("Failed to add dish: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn get_dish(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid dish id");
    };

    match context.dishes_storage.get(id).await {
        Ok(Some(dish)) => Response::OK().with_json(DishResponse::from(&dish)),
        Ok(None) => ErrorResponse::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to get dish: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn update_dish(
    Path(id): Path<&str>,
    Json(payload): Json<UpdateDishPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid dish id");
    };

    let mut dish = match context.dishes_storage.get(id).await {
        Ok(Some(dish)) => dish,
        Ok(None) => return ErrorResponse::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to get dish for update: {error}");
            return ErrorResponse::internal_error();
        }
    };

    dish.name = payload.name;
    dish.kind = payload.kind;
    dish.output_grams = payload.output_grams;
    dish.image = payload.image;
    dish.updated_at = Some(OffsetDateTime::now_utc());

    match context.dishes_storage.update(&dish).await {
        Ok(()) => Response::OK().with_json(DishResponse::from(&dish)),
        Err(error) => {
            eprintln!("Failed to update dish: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn remove_dish(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid dish id");
    };

    match context.dishes_storage.remove(id).await {
        Ok(()) => Response::NoContent(),
        Err(error) => {
            eprintln!("Failed to remove dish: {error}");
            ErrorResponse::internal_error()
        }
    }
}
