use std::future::Future;
use uuid::Uuid;

use crate::contracts::{StorageResult, specification::ProductSpecification};
use crate::models::product::Product;

pub trait ProductsStorage {
    fn add(&self, product: Product) -> impl Future<Output = StorageResult<()>>;
    fn get(&self, specification: ProductSpecification) -> impl Future<Output = StorageResult<Option<Product>>>;
    fn list(&self) -> impl Future<Output = StorageResult<Vec<Product>>>;
    fn remove(&self, uuid: Uuid) -> impl Future<Output = StorageResult<()>>;
    fn update(&self, product: &Product) -> impl Future<Output = StorageResult<()>>;
}