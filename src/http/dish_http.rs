use ohkami::{
    claw::{Json, Path},
    fang::Context,
    Response,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    contracts::dish_contract::DishesStorage,
    http::{ErrorResponse, RequestContext},
    models::{
        dish::Dish,
        value_objects::{FormatOptions, Name, NonNegativeFloat},
    },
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
            id: dish.id.value().to_string(),
            name: dish.name.value().to_string(),
            kind: dish.kind.value().to_string(),
            output_grams: dish.output_grams.value(),
            image: dish.image.as_ref().map(|img| img.value().to_string()),
        }
    }
}

pub async fn add_dish(
    Json(payload): Json<AddDishPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let name = match Name::new_with_format(
        payload.name,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(name) => name,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let kind = match Name::new_with_format(
        payload.kind,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(kind) => kind,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let output_grams = match NonNegativeFloat::new(payload.output_grams) {
        Ok(val) => val,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let image = match payload.image {
        Some(img) => match Name::new_with_format(img, vec![FormatOptions::Trim]) {
            Ok(valid_img) => Some(valid_img),
            Err(err) => return ErrorResponse::bad_request(err.as_str()),
        },
        None => None,
    };

    let dish = Dish::create_new(name, kind, output_grams, image);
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

    let name = match Name::new_with_format(
        payload.name,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(name) => name,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let kind = match Name::new_with_format(
        payload.kind,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(kind) => kind,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let output_grams = match NonNegativeFloat::new(payload.output_grams) {
        Ok(val) => val,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let image = match payload.image {
        Some(img) => match Name::new_with_format(img, vec![FormatOptions::Trim]) {
            Ok(valid_img) => Some(valid_img),
            Err(err) => return ErrorResponse::bad_request(err.as_str()),
        },
        None => None,
    };

    let mut dish = match context.dishes_storage.get(id).await {
        Ok(Some(dish)) => dish,
        Ok(None) => return ErrorResponse::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to get dish for update: {error}");
            return ErrorResponse::internal_error();
        }
    };

    dish.name = name;
    dish.kind = kind;
    dish.output_grams = output_grams;
    dish.image = image;
    dish.record_lifetime.mark_updated();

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
