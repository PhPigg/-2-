use std::future::Future;

use uuid::Uuid;

use crate::contracts::specification::SqlSpecification;
use crate::models::dish::Dish;

pub trait DishesStorage {
    fn add(&self, dish: Dish) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;

    fn get(
        &self,
        uuid: Uuid,
    ) -> impl Future<Output = Result<Option<Dish>, Box<dyn std::error::Error>>>;

    fn find_by_spec<S: SqlSpecification>(
        &self,
        spec: &S,
    ) -> impl Future<Output = Result<Vec<Dish>, Box<dyn std::error::Error>>>;

    fn remove(&self, uuid: Uuid) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;

    fn update(&self, dish: &Dish) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;
}
