use std::future::Future;

use uuid::Uuid;

use crate::contracts::specification::SqlSpecification;
use crate::models::product::Product;

pub trait ProductsStorage {
    fn add(&self, product: Product)
        -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;

    fn get(
        &self,
        uuid: Uuid,
    ) -> impl Future<Output = Result<Option<Product>, Box<dyn std::error::Error>>>;

    fn find_by_spec<S: SqlSpecification>(
        &self,
        spec: &S,
    ) -> impl Future<Output = Result<Vec<Product>, Box<dyn std::error::Error>>>;

    fn remove(&self, uuid: Uuid) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;

    fn update(
        &self,
        product: &Product,
    ) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;
}
