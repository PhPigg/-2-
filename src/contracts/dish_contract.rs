use std::future::Future;
use uuid::Uuid;

use crate::contracts::{StorageResult, specification::DishSpecification};
use crate::models::dish::Dish;

pub trait DishesStorage {
    fn add(&self, dish: Dish) -> impl Future<Output = StorageResult<()>>;
    fn get(&self, specification: DishSpecification) -> impl Future<Output = StorageResult<Option<Dish>>>;
    fn list(&self) -> impl Future<Output = StorageResult<Vec<Dish>>>;
    fn remove(&self, uuid: Uuid) -> impl Future<Output = StorageResult<()>>;
    fn update(&self, dish: &Dish) -> impl Future<Output = StorageResult<()>>;
}