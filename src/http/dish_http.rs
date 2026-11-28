use ohkami::{
    claw::{Json, Path},
    fang::Context,
    Response,
};
use serde::{Deserialize, Serialize};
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
        dish::Dish,
        value_objects::{EntityId, FormatOptions, Name, NonNegativeFloat},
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
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let kind = match Name::new_with_format(
        payload.kind,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(kind) => kind,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let output_grams = match NonNegativeFloat::new(payload.output_grams) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let image = match payload.image {
        Some(img) => match Name::new_with_format(img, vec![FormatOptions::Trim]) {
            Ok(valid_img) => Some(valid_img),
            Err(err) => return Envelope::bad_request(err.to_string()),
        },
        None => None,
    };

    let spec = DishSpecification::new().with_name(name.clone());
    match context.dishes_storage.get(spec).await {
        Ok(Some(_)) => {
            return Envelope::conflict("dish with this name already exists");
        }
        Err(error) => {
            eprintln!("Failed to check duplicate dish: {error}");
            return Envelope::internal_error(error.to_string());
        }
        Ok(None) => {}
    }

    let dish = Dish::create_new(name, kind, output_grams, image);
    let response_body = DishResponse::from(&dish);

    match context.dishes_storage.add(dish).await {
        Ok(()) => Envelope::created(response_body),
        Err(error) => {
            eprintln!("Failed to add dish: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn get_dish(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid dish id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid dish id");
    };

    match context
        .dishes_storage
        .get(DishSpecification::new().with_id(entity_id))
        .await
    {
        Ok(Some(dish)) => Envelope::ok(DishResponse::from(&dish)),
        Ok(None) => Envelope::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to get dish: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn update_dish(
    Path(id): Path<&str>,
    Json(payload): Json<UpdateDishPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid dish id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid dish id");
    };

    let name = match Name::new_with_format(
        payload.name,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(name) => name,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let kind = match Name::new_with_format(
        payload.kind,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(kind) => kind,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let output_grams = match NonNegativeFloat::new(payload.output_grams) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let image = match payload.image {
        Some(img) => match Name::new_with_format(img, vec![FormatOptions::Trim]) {
            Ok(valid_img) => Some(valid_img),
            Err(err) => return Envelope::bad_request(err.to_string()),
        },
        None => None,
    };

    let mut dish = match context
        .dishes_storage
        .get(DishSpecification::new().with_id(entity_id))
        .await
    {
        Ok(Some(dish)) => dish,
        Ok(None) => return Envelope::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to get dish for update: {error}");
            return Envelope::internal_error(error.to_string());
        }
    };

    let spec = DishSpecification::new().with_name(name.clone());
    match context.dishes_storage.get(spec).await {
        Ok(Some(existing)) if existing.id != dish.id => {
            return Envelope::conflict("dish with this name already exists");
        }
        Err(error) => {
            eprintln!("Failed to check duplicate dish on update: {error}");
            return Envelope::internal_error(error.to_string());
        }
        _ => {}
    }

    dish.name = name;
    dish.kind = kind;
    dish.output_grams = output_grams;
    dish.image = image;
    dish.record_lifetime.mark_updated();

    match context.dishes_storage.update(&dish).await {
        Ok(()) => Envelope::ok(DishResponse::from(&dish)),
        Err(error) => {
            eprintln!("Failed to update dish: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn remove_dish(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid dish id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid dish id");
    };

    let dish = match context
        .dishes_storage
        .get(DishSpecification::new().with_id(entity_id))
        .await
    {
        Ok(Some(dish)) => dish,
        Ok(None) => return Envelope::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to get dish before delete: {error}");
            return Envelope::internal_error(error.to_string());
        }
    };

    let recipe_spec = RecipeSpecification::new().with_dish_id(dish.id);
    if let Ok(Some(_)) = context.recipes_storage.get(recipe_spec).await {
        return Envelope::conflict("cannot delete dish with existing recipes");
    }

    let cooking_spec = CookingSpecification::new().with_dish_id(dish.id);
    if let Ok(Some(_)) = context.cookings_storage.get(cooking_spec).await {
        return Envelope::conflict("cannot delete dish with existing cookings");
    }

    match context.dishes_storage.remove(uuid).await {
        Ok(()) => Envelope::ok("dish deleted"),
        Err(error) => {
            eprintln!("Failed to remove dish: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}