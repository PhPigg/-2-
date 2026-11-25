use ohkami::{
    claw::{Json, Path},
    fang::Context,
    Response,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    contracts::{dish_contract::DishesStorage, recipe_contract::RecipesStorage},
    http::{ErrorResponse, RequestContext},
    models::{
        recipe::Recipe,
        value_objects::{FormatOptions, Name, PositiveInt},
    },
};

#[derive(Deserialize)]
pub struct AddRecipePayload {
    pub dish_id: String,
    pub cooking_time_min: i32,
    pub technology: String,
}

#[derive(Deserialize)]
pub struct UpdateRecipePayload {
    pub cooking_time_min: i32,
    pub technology: String,
}

#[derive(Serialize)]
pub struct RecipeResponse {
    pub id: String,
    pub dish_id: String,
    pub cooking_time_min: i32,
    pub technology: String,
}

impl From<&Recipe> for RecipeResponse {
    fn from(recipe: &Recipe) -> Self {
        Self {
            id: recipe.id.value().to_string(),
            dish_id: recipe.dish_id.value().to_string(),
            cooking_time_min: recipe.cooking_time_min.value(),
            technology: recipe.technology.value().to_string(),
        }
    }
}

pub async fn add_recipe(
    Json(payload): Json<AddRecipePayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(dish_id) = Uuid::parse_str(&payload.dish_id) else {
        return ErrorResponse::bad_request("invalid dish id");
    };

    let cooking_time_min = match PositiveInt::new(payload.cooking_time_min) {
        Ok(val) => val,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let technology = match Name::new_with_format(
        payload.technology,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(tech) => tech,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let dish = match context.dishes_storage.get(dish_id).await {
        Ok(Some(dish)) => dish,
        Ok(None) => return ErrorResponse::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to find dish for recipe: {error}");
            return ErrorResponse::internal_error();
        }
    };

    let recipe = Recipe::create_new(&dish, cooking_time_min, technology);
    let response_body = RecipeResponse::from(&recipe);

    match context.recipes_storage.add(recipe).await {
        Ok(()) => Response::Created().with_json(response_body),
        Err(error) => {
            eprintln!("Failed to add recipe: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn get_recipe(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid recipe id");
    };

    match context.recipes_storage.get(id).await {
        Ok(Some(recipe)) => Response::OK().with_json(RecipeResponse::from(&recipe)),
        Ok(None) => ErrorResponse::not_found("recipe not found"),
        Err(error) => {
            eprintln!("Failed to get recipe: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn update_recipe(
    Path(id): Path<&str>,
    Json(payload): Json<UpdateRecipePayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid recipe id");
    };

    let cooking_time_min = match PositiveInt::new(payload.cooking_time_min) {
        Ok(val) => val,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let technology = match Name::new_with_format(
        payload.technology,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(tech) => tech,
        Err(err) => return ErrorResponse::bad_request(err.as_str()),
    };

    let mut recipe = match context.recipes_storage.get(id).await {
        Ok(Some(recipe)) => recipe,
        Ok(None) => return ErrorResponse::not_found("recipe not found"),
        Err(error) => {
            eprintln!("Failed to get recipe for update: {error}");
            return ErrorResponse::internal_error();
        }
    };

    recipe.cooking_time_min = cooking_time_min;
    recipe.technology = technology;
    recipe.record_lifetime.mark_updated();

    match context.recipes_storage.update(&recipe).await {
        Ok(()) => Response::OK().with_json(RecipeResponse::from(&recipe)),
        Err(error) => {
            eprintln!("Failed to update recipe: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn remove_recipe(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid recipe id");
    };

    match context.recipes_storage.remove(id).await {
        Ok(()) => Response::NoContent(),
        Err(error) => {
            eprintln!("Failed to remove recipe: {error}");
            ErrorResponse::internal_error()
        }
    }
}
