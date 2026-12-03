use std::future::Future;
use uuid::Uuid;

use crate::contracts::{StorageResult, specification::CookingSpecification};
use crate::models::cooking::Cooking;

pub trait CookingsStorage {
    fn add(&self, cooking: Cooking) -> impl Future<Output = StorageResult<()>>;
    fn get(&self, specification: CookingSpecification) -> impl Future<Output = StorageResult<Option<Cooking>>>;
    fn list(&self) -> impl Future<Output = StorageResult<Vec<Cooking>>>;
    fn remove(&self, uuid: Uuid) -> impl Future<Output = StorageResult<()>>;
    fn update(&self, cooking: &Cooking) -> impl Future<Output = StorageResult<()>>;
}