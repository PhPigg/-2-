use ohkami::{
    claw::{Json, Path},
    fang::Context,
    Response,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    contracts::{
        dish_contract::DishesStorage, recipe_contract::RecipesStorage,
        specification::RecipeByDishIdSpec,
    },
    http::{Envelope, RequestContext},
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
        return Envelope::bad_request("invalid dish id");
    };

    let cooking_time_min = match PositiveInt::new(payload.cooking_time_min) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.as_str()),
    };

    let technology = match Name::new_with_format(
        payload.technology,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(tech) => tech,
        Err(err) => return Envelope::bad_request(err.as_str()),
    };

    let dish = match context.dishes_storage.get(dish_id).await {
        Ok(Some(dish)) => dish,
        Ok(None) => return Envelope::not_found("dish not found"),
        Err(error) => {
            eprintln!("Failed to find dish for recipe: {error}");
            return Envelope::internal_error();
        }
    };

    let spec = RecipeByDishIdSpec { dish_id: dish.id };
    match context.recipes_storage.find_by_spec(&spec).await {
        Ok(existing) if !existing.is_empty() => {
            return Envelope::conflict("recipe for this dish already exists");
        }
        Err(error) => {
            eprintln!("Failed to check existing recipe: {error}");
            return Envelope::internal_error();
        }
        _ => {}
    }

    let recipe = Recipe::create_new(&dish, cooking_time_min, technology);
    let response_body = RecipeResponse::from(&recipe);

    match context.recipes_storage.add(recipe).await {
        Ok(()) => Envelope::created(response_body),
        Err(error) => {
            eprintln!("Failed to add recipe: {error}");
            Envelope::internal_error()
        }
    }
}

pub async fn get_recipe(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid recipe id");
    };

    match context.recipes_storage.get(id).await {
        Ok(Some(recipe)) => Envelope::ok(RecipeResponse::from(&recipe)),
        Ok(None) => Envelope::not_found("recipe not found"),
        Err(error) => {
            eprintln!("Failed to get recipe: {error}");
            Envelope::internal_error()
        }
    }
}

pub async fn update_recipe(
    Path(id): Path<&str>,
    Json(payload): Json<UpdateRecipePayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid recipe id");
    };

    let cooking_time_min = match PositiveInt::new(payload.cooking_time_min) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.as_str()),
    };

    let technology = match Name::new_with_format(
        payload.technology,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(tech) => tech,
        Err(err) => return Envelope::bad_request(err.as_str()),
    };

    let mut recipe = match context.recipes_storage.get(id).await {
        Ok(Some(recipe)) => recipe,
        Ok(None) => return Envelope::not_found("recipe not found"),
        Err(error) => {
            eprintln!("Failed to get recipe for update: {error}");
            return Envelope::internal_error();
        }
    };

    recipe.cooking_time_min = cooking_time_min;
    recipe.technology = technology;
    recipe.record_lifetime.mark_updated();

    match context.recipes_storage.update(&recipe).await {
        Ok(()) => Envelope::ok(RecipeResponse::from(&recipe)),
        Err(error) => {
            eprintln!("Failed to update recipe: {error}");
            Envelope::internal_error()
        }
    }
}

pub async fn remove_recipe(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid recipe id");
    };

    match context.recipes_storage.get(id).await {
        Ok(Some(_)) => {}
        Ok(None) => return Envelope::not_found("recipe not found"),
        Err(error) => {
            eprintln!("Failed to check recipe before delete: {error}");
            return Envelope::internal_error();
        }
    }

    match context.recipes_storage.remove(id).await {
        Ok(()) => Envelope::ok("recipe deleted"),
        Err(error) => {
            eprintln!("Failed to remove recipe: {error}");
            Envelope::internal_error()
        }
    }
}
