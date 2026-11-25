use ohkami::Response;
use serde::Serialize;
use std::sync::Arc;
use time::OffsetDateTime;

use crate::contracts_impl::cooking_sqlite_storage::CookingsSqliteStorage;
use crate::contracts_impl::dish_sqlite_storage::DishesSqliteStorage;
use crate::contracts_impl::product_sqlite_storage::ProductsSqliteStorage;
use crate::contracts_impl::recipe_sqlite_storage::RecipesSqliteStorage;

pub mod cooking_http;
pub mod dish_http;
pub mod product_http;
pub mod recipe_http;

#[derive(Serialize)]
pub struct Envelope<T: Serialize> {
    pub data: Option<T>,
    pub error_message: Option<String>,
    pub time_generated: String,
}

impl<T: Serialize> Envelope<T> {
    pub fn ok(data: T) -> Response {
        Response::OK().with_json(Self {
            data: Some(data),
            error_message: None,
            time_generated: crate::utils::fmt(OffsetDateTime::now_utc()),
        })
    }

    pub fn created(data: T) -> Response {
        Response::Created().with_json(Self {
            data: Some(data),
            error_message: None,
            time_generated: crate::utils::fmt(OffsetDateTime::now_utc()),
        })
    }
}

impl Envelope<()> {
    pub fn bad_request(message: &str) -> Response {
        Response::BadRequest().with_json(Self {
            data: None,
            error_message: Some(message.to_string()),
            time_generated: crate::utils::fmt(OffsetDateTime::now_utc()),
        })
    }

    pub fn not_found(message: &str) -> Response {
        Response::NotFound().with_json(Self {
            data: None,
            error_message: Some(message.to_string()),
            time_generated: crate::utils::fmt(OffsetDateTime::now_utc()),
        })
    }

    pub fn conflict(message: &str) -> Response {
        Response::Conflict().with_json(Self {
            data: None,
            error_message: Some(message.to_string()),
            time_generated: crate::utils::fmt(OffsetDateTime::now_utc()),
        })
    }

    pub fn internal_error() -> Response {
        Response::InternalServerError().with_json(Self {
            data: None,
            error_message: Some("database error".to_string()),
            time_generated: crate::utils::fmt(OffsetDateTime::now_utc()),
        })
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
