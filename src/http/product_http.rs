use ohkami::{
    claw::{Json, Path},
    fang::Context,
    Response,
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    contracts::product_contract::ProductsStorage,
    http::{ErrorResponse, RequestContext},
    models::product::Product,
};

#[derive(Deserialize)]
pub struct AddProductPayload {
    pub name: String,
    pub calories_per_100g: f32,
    pub weight_grams: f32,
    pub price_per_kg: f32,
}

#[derive(Deserialize)]
pub struct UpdateProductPayload {
    pub name: String,
    pub calories_per_100g: f32,
    pub weight_grams: f32,
    pub price_per_kg: f32,
}

#[derive(Serialize)]
pub struct ProductResponse {
    pub id: String,
    pub name: String,
    pub calories_per_100g: f32,
    pub weight_grams: f32,
    pub price_per_kg: f32,
}

impl From<&Product> for ProductResponse {
    fn from(product: &Product) -> Self {
        Self {
            id: product.id.to_string(),
            name: product.name.clone(),
            calories_per_100g: product.calories_per_100g,
            weight_grams: product.weight_grams,
            price_per_kg: product.price_per_kg,
        }
    }
}

pub async fn add_product(
    Json(payload): Json<AddProductPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let product = Product::create_new(
        payload.name,
        payload.calories_per_100g,
        payload.weight_grams,
        payload.price_per_kg,
    );
    let response_body = ProductResponse::from(&product);

    match context.products_storage.add(product).await {
        Ok(()) => Response::Created().with_json(response_body),
        Err(error) => {
            eprintln!("Failed to add product: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn get_product(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid product id");
    };

    match context.products_storage.get(id).await {
        Ok(Some(product)) => Response::OK().with_json(ProductResponse::from(&product)),
        Ok(None) => ErrorResponse::not_found("product not found"),
        Err(error) => {
            eprintln!("Failed to get product: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn update_product(
    Path(id): Path<&str>,
    Json(payload): Json<UpdateProductPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid product id");
    };

    let mut product = match context.products_storage.get(id).await {
        Ok(Some(product)) => product,
        Ok(None) => return ErrorResponse::not_found("product not found"),
        Err(error) => {
            eprintln!("Failed to get product for update: {error}");
            return ErrorResponse::internal_error();
        }
    };

    product.name = payload.name;
    product.calories_per_100g = payload.calories_per_100g;
    product.weight_grams = payload.weight_grams;
    product.price_per_kg = payload.price_per_kg;
    product.updated_at = Some(OffsetDateTime::now_utc());

    match context.products_storage.update(&product).await {
        Ok(()) => Response::OK().with_json(ProductResponse::from(&product)),
        Err(error) => {
            eprintln!("Failed to update product: {error}");
            ErrorResponse::internal_error()
        }
    }
}

pub async fn remove_product(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(id) = Uuid::parse_str(id) else {
        return ErrorResponse::bad_request("invalid product id");
    };

    match context.products_storage.remove(id).await {
        Ok(()) => Response::NoContent(),
        Err(error) => {
            eprintln!("Failed to remove product: {error}");
            ErrorResponse::internal_error()
        }
    }
}
