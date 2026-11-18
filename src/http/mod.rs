use std::sync::Arc;
use ohkami::Response;
use serde::Serialize;

use crate::contracts_impl::cooking_sqlite_storage::CookingsSqliteStorage;
use crate::contracts_impl::dish_sqlite_storage::DishesSqliteStorage;
use crate::contracts_impl::product_sqlite_storage::ProductsSqliteStorage;
use crate::contracts_impl::recipe_sqlite_storage::RecipesSqliteStorage;

pub mod cooking_http;
pub mod dish_http;
pub mod product_http;
pub mod recipe_http;

#[derive(Serialize)]
pub struct ErrorResponse {
    pub message: &'static str,
}

impl ErrorResponse {
    pub fn bad_request(message: &'static str) -> Response {
        Response::BadRequest().with_json(Self { message })
    }

    pub fn not_found(message: &'static str) -> Response {
        Response::NotFound().with_json(Self { message })
    }

    pub fn internal_error() -> Response {
        Response::InternalServerError().with_json(Self {
            message: "database error",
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
