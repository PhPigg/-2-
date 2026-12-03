use async_sqlite::Pool;
use ohkami::{Ohkami, Response, Route, Status, fang::Context};
use serde::Serialize;
use std::sync::Arc;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::contracts::cooking_contract::CookingsStorage;
use crate::contracts::dish_contract::DishesStorage;
use crate::contracts::product_contract::ProductsStorage;
use crate::contracts::recipe_contract::RecipesStorage;
use crate::contracts_impl::cooking_sqlite_storage::CookingsSqliteStorage;
use crate::contracts_impl::dish_sqlite_storage::DishesSqliteStorage;
use crate::contracts_impl::product_sqlite_storage::ProductsSqliteStorage;
use crate::contracts_impl::recipe_sqlite_storage::RecipesSqliteStorage;

pub mod cooking_http;
pub mod dish_http;
pub mod product_http;
pub mod recipe_http;

use cooking_http::{add_cooking, get_cooking, remove_cooking, update_cooking};
use dish_http::{add_dish, get_dish, remove_dish, update_dish};
use product_http::{add_product, get_product, remove_product, update_product};
use recipe_http::{add_recipe, get_recipe, remove_recipe, update_recipe};

fn serialize_offset_datetime<S>(
    value: &OffsetDateTime,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let text = value
        .format(&Rfc3339)
        .map_err(serde::ser::Error::custom)?;
    serializer.serialize_str(&text)
}

fn serialize_optional_offset_datetime<S>(
    value: &Option<OffsetDateTime>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    match value {
        Some(dt) => {
            let text = dt.format(&Rfc3339).map_err(serde::ser::Error::custom)?;
            serializer.serialize_str(&text)
        }
        None => serializer.serialize_none(),
    }
}

#[derive(Serialize)]
pub struct Envelope<T>
where
    T: Serialize,
{
    pub data: Option<T>,
    pub error: Option<String>,
    pub status: i32,
    #[serde(serialize_with = "serialize_offset_datetime")]
    pub date: OffsetDateTime,
}

impl<T> Envelope<T>
where
    T: Serialize,
{
    fn resolve_ohkami_status_code(&self) -> Status {
        match self.status {
            100..=103
            | 200..=208
            | 226
            | 300..=304
            | 307..=308
            | 400..=401
            | 403..=418
            | 421..=424
            | 426
            | 428..=429
            | 431
            | 451
            | 500..=508
            | 510..=511 => Status::from(self.status as u16),
            _ => Status::InternalServerError,
        }
    }

    pub fn into_response(self) -> Response {
        let status = self.resolve_ohkami_status_code();
        Response::new(status).with_json(self)
    }

    pub fn ok(data: T) -> Response {
        Self {
            data: Some(data),
            error: None,
            status: 200,
            date: OffsetDateTime::now_utc(),
        }
        .into_response()
    }

    pub fn created(data: T) -> Response {
        Self {
            data: Some(data),
            error: None,
            status: 201,
            date: OffsetDateTime::now_utc(),
        }
        .into_response()
    }
}

impl Envelope<()> {
    fn current_error(status: i32, error: Option<String>) -> Self {
        Self {
            data: None,
            error,
            status,
            date: OffsetDateTime::now_utc(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Response {
        Self::current_error(400, Some(message.into())).into_response()
    }

    pub fn not_found(message: impl Into<String>) -> Response {
        Self::current_error(404, Some(message.into())).into_response()
    }

    pub fn conflict(message: impl Into<String>) -> Response {
        Self::current_error(409, Some(message.into())).into_response()
    }

    pub fn internal_error(message: impl Into<String>) -> Response {
        Self::current_error(500, Some(message.into())).into_response()
    }
}

#[derive(Serialize)]
struct ProductListItem {
    id: String,
    name: String,
    calories_per_100g: f32,
    weight_grams: f32,
    price_per_kg: f32,
    #[serde(serialize_with = "serialize_offset_datetime")]
    created_at: OffsetDateTime,
    #[serde(serialize_with = "serialize_optional_offset_datetime")]
    updated_at: Option<OffsetDateTime>,
    #[serde(serialize_with = "serialize_optional_offset_datetime")]
    deleted_at: Option<OffsetDateTime>,
}

#[derive(Serialize)]
struct DishListItem {
    id: String,
    name: String,
    kind: String,
    output_grams: f32,
    image: Option<String>,
    #[serde(serialize_with = "serialize_offset_datetime")]
    created_at: OffsetDateTime,
    #[serde(serialize_with = "serialize_optional_offset_datetime")]
    updated_at: Option<OffsetDateTime>,
    #[serde(serialize_with = "serialize_optional_offset_datetime")]
    deleted_at: Option<OffsetDateTime>,
}

#[derive(Serialize)]
struct RecipeListItem {
    id: String,
    dish_id: String,
    cooking_time_min: i32,
    technology: String,
    #[serde(serialize_with = "serialize_offset_datetime")]
    created_at: OffsetDateTime,
    #[serde(serialize_with = "serialize_optional_offset_datetime")]
    updated_at: Option<OffsetDateTime>,
    #[serde(serialize_with = "serialize_optional_offset_datetime")]
    deleted_at: Option<OffsetDateTime>,
}

#[derive(Serialize)]
struct CookingListItem {
    id: String,
    dish_id: String,
    portions: i32,
    cooked_at: String,
    #[serde(serialize_with = "serialize_offset_datetime")]
    created_at: OffsetDateTime,
    #[serde(serialize_with = "serialize_optional_offset_datetime")]
    deleted_at: Option<OffsetDateTime>,
}

async fn list_products(Context(context): Context<'_, RequestContext>) -> Response {
    match context.products_storage.list().await {
        Ok(items) => {
            let response: Vec<ProductListItem> = items
                .iter()
                .map(|p| ProductListItem {
                    id: p.id.value().to_string(),
                    name: p.name.value().to_string(),
                    calories_per_100g: p.calories_per_100g.value(),
                    weight_grams: p.weight_grams.value(),
                    price_per_kg: p.price_per_kg.value(),
                    created_at: p.record_lifetime.created_at,
                    updated_at: p.record_lifetime.updated_at,
                    deleted_at: p.record_lifetime.deleted_at,
                })
                .collect();
            Envelope::ok(response)
        }
        Err(error) => {
            eprintln!("Failed to list products: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

async fn list_dishes(Context(context): Context<'_, RequestContext>) -> Response {
    match context.dishes_storage.list().await {
        Ok(items) => {
            let response: Vec<DishListItem> = items
                .iter()
                .map(|d| DishListItem {
                    id: d.id.value().to_string(),
                    name: d.name.value().to_string(),
                    kind: d.kind.value().to_string(),
                    output_grams: d.output_grams.value(),
                    image: d.image.as_ref().map(|img| img.value().to_string()),
                    created_at: d.record_lifetime.created_at,
                    updated_at: d.record_lifetime.updated_at,
                    deleted_at: d.record_lifetime.deleted_at,
                })
                .collect();
            Envelope::ok(response)
        }
        Err(error) => {
            eprintln!("Failed to list dishes: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

async fn list_recipes(Context(context): Context<'_, RequestContext>) -> Response {
    match context.recipes_storage.list().await {
        Ok(items) => {
            let response: Vec<RecipeListItem> = items
                .iter()
                .map(|r| RecipeListItem {
                    id: r.id.value().to_string(),
                    dish_id: r.dish_id.value().to_string(),
                    cooking_time_min: r.cooking_time_min.value(),
                    technology: r.technology.value().to_string(),
                    created_at: r.record_lifetime.created_at,
                    updated_at: r.record_lifetime.updated_at,
                    deleted_at: r.record_lifetime.deleted_at,
                })
                .collect();
            Envelope::ok(response)
        }
        Err(error) => {
            eprintln!("Failed to list recipes: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

async fn list_cookings(Context(context): Context<'_, RequestContext>) -> Response {
    match context.cookings_storage.list().await {
        Ok(items) => {
            let response: Vec<CookingListItem> = items
                .iter()
                .map(|c| CookingListItem {
                    id: c.id.value().to_string(),
                    dish_id: c.dish_id.value().to_string(),
                    portions: c.portions.value(),
                    cooked_at: crate::utils::fmt(c.cooked_at),
                    created_at: c.record_lifetime.created_at,
                    deleted_at: c.record_lifetime.deleted_at,
                })
                .collect();
            Envelope::ok(response)
        }
        Err(error) => {
            eprintln!("Failed to list cookings: {error}");
            Envelope::internal_error(error.to_string())
        }
    }
}

#[derive(Clone)]
pub struct RequestContext {
    pub cookings_storage: Arc<CookingsSqliteStorage>,
    pub dishes_storage: Arc<DishesSqliteStorage>,
    pub products_storage: Arc<ProductsSqliteStorage>,
    pub recipes_storage: Arc<RecipesSqliteStorage>,
}

impl RequestContext {
    pub fn new(
        cookings_storage: Arc<CookingsSqliteStorage>,
        dishes_storage: Arc<DishesSqliteStorage>,
        products_storage: Arc<ProductsSqliteStorage>,
        recipes_storage: Arc<RecipesSqliteStorage>,
    ) -> Self {
        Self {
            cookings_storage,
            dishes_storage,
            products_storage,
            recipes_storage,
        }
    }
}

fn create_products_routes(context: RequestContext) -> Ohkami {
    Ohkami::new((
        Context::new(context),
        "/".GET(list_products).POST(add_product),
        "/:id"
            .GET(get_product)
            .PUT(update_product)
            .DELETE(remove_product),
    ))
}

fn create_dishes_routes(context: RequestContext) -> Ohkami {
    Ohkami::new((
        Context::new(context),
        "/".GET(list_dishes).POST(add_dish),
        "/:id"
            .GET(get_dish)
            .PUT(update_dish)
            .DELETE(remove_dish),
    ))
}

fn create_cookings_routes(context: RequestContext) -> Ohkami {
    Ohkami::new((
        Context::new(context),
        "/".GET(list_cookings).POST(add_cooking),
        "/:id"
            .GET(get_cooking)
            .PUT(update_cooking)
            .DELETE(remove_cooking),
    ))
}

fn create_recipes_routes(context: RequestContext) -> Ohkami {
    Ohkami::new((
        Context::new(context),
        "/".GET(list_recipes).POST(add_recipe),
        "/:id"
            .GET(get_recipe)
            .PUT(update_recipe)
            .DELETE(remove_recipe),
    ))
}

/// Корень композиции.
pub fn root(pool: Arc<Pool>) -> Ohkami {
    let cookings_storage = Arc::new(CookingsSqliteStorage::new(Arc::clone(&pool)));
    let dishes_storage = Arc::new(DishesSqliteStorage::new(Arc::clone(&pool)));
    let products_storage = Arc::new(ProductsSqliteStorage::new(Arc::clone(&pool)));
    let recipes_storage = Arc::new(RecipesSqliteStorage::new(Arc::clone(&pool)));

    let context = RequestContext::new(
        cookings_storage,
        dishes_storage,
        products_storage,
        recipes_storage,
    );

    Ohkami::new("/api".By(Ohkami::new((
        "/products".By(create_products_routes(context.clone())),
        "/dishes".By(create_dishes_routes(context.clone())),
        "/cookings".By(create_cookings_routes(context.clone())),
        "/recipes".By(create_recipes_routes(context)),
    ))))
}