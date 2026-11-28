use ohkami::{
    claw::{Json, Path},
    fang::Context,
    Response,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    contracts::{product_contract::ProductsStorage, specification::ProductSpecification},
    http::{Envelope, RequestContext},
    models::{
        product::Product,
        value_objects::{EntityId, FormatOptions, Name, NonNegativeFloat},
    },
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
            id: product.id.value().to_string(),
            name: product.name.value().to_string(),
            calories_per_100g: product.calories_per_100g.value(),
            weight_grams: product.weight_grams.value(),
            price_per_kg: product.price_per_kg.value(),
        }
    }
}

pub async fn add_product(
    Json(payload): Json<AddProductPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let name = match Name::new_with_format(
        payload.name,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(name) => name,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let calories_per_100g = match NonNegativeFloat::new(payload.calories_per_100g) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let weight_grams = match NonNegativeFloat::new(payload.weight_grams) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let price_per_kg = match NonNegativeFloat::new(payload.price_per_kg) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let spec = ProductSpecification::new().with_name(name.clone());
    match context.products_storage.get(spec).await {
        Ok(Some(_)) => {
            return Envelope::conflict("product with this name already exists");
        }
        Err(error) => {
            eprintln!("Failed to check duplicate product: {error}");
            return Envelope::internal_error(error.to_string());
        }
        Ok(None) => {}
    }

    let product = Product::create_new(name, calories_per_100g, weight_grams, price_per_kg);
    let response_body = ProductResponse::from(&product);

    match context.products_storage.add(product).await {
        Ok(()) => Envelope::created(response_body),
        Err(error) => {
            eprintln!("Failed to add product: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn get_product(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid product id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid product id");
    };

    let spec = ProductSpecification::new().with_id(entity_id);
    match context.products_storage.get(spec).await {
        Ok(Some(product)) => Envelope::ok(ProductResponse::from(&product)),
        Ok(None) => Envelope::not_found("product not found"),
        Err(error) => {
            eprintln!("Failed to get product: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn update_product(
    Path(id): Path<&str>,
    Json(payload): Json<UpdateProductPayload>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid product id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid product id");
    };

    let name = match Name::new_with_format(
        payload.name,
        vec![FormatOptions::Trim, FormatOptions::FirstLetterToUpper],
    ) {
        Ok(name) => name,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let calories_per_100g = match NonNegativeFloat::new(payload.calories_per_100g) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let weight_grams = match NonNegativeFloat::new(payload.weight_grams) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let price_per_kg = match NonNegativeFloat::new(payload.price_per_kg) {
        Ok(val) => val,
        Err(err) => return Envelope::bad_request(err.to_string()),
    };

    let mut product = match context
        .products_storage
        .get(ProductSpecification::new().with_id(entity_id))
        .await
    {
        Ok(Some(product)) => product,
        Ok(None) => return Envelope::not_found("product not found"),
        Err(error) => {
            eprintln!("Failed to get product for update: {error}");
            return Envelope::internal_error(error.to_string());
        }
    };

    let spec = ProductSpecification::new().with_name(name.clone());
    match context.products_storage.get(spec).await {
        Ok(Some(existing)) if existing.id != product.id => {
            return Envelope::conflict("product with this name already exists");
        }
        Err(error) => {
            eprintln!("Failed to check duplicate product on update: {error}");
            return Envelope::internal_error(error.to_string());
        }
        _ => {}
    }

    product.name = name;
    product.calories_per_100g = calories_per_100g;
    product.weight_grams = weight_grams;
    product.price_per_kg = price_per_kg;
    product.record_lifetime.mark_updated();

    match context.products_storage.update(&product).await {
        Ok(()) => Envelope::ok(ProductResponse::from(&product)),
        Err(error) => {
            eprintln!("Failed to update product: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

pub async fn remove_product(
    Path(id): Path<&str>,
    Context(context): Context<'_, RequestContext>,
) -> Response {
    let Ok(uuid) = Uuid::parse_str(id) else {
        return Envelope::bad_request("invalid product id");
    };
    let Ok(entity_id) = EntityId::create(uuid) else {
        return Envelope::bad_request("invalid product id");
    };

    match context
        .products_storage
        .get(ProductSpecification::new().with_id(entity_id))
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return Envelope::not_found("product not found"),
        Err(error) => {
            eprintln!("Failed to check product before delete: {error}");
            return Envelope::internal_error(error.to_string());
        }
    }

    match context.products_storage.remove(uuid).await {
        Ok(()) => Envelope::ok("product deleted"),
        Err(error) => {
            eprintln!("Failed to remove product: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}