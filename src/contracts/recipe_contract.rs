use std::future::Future;
use uuid::Uuid;

use crate::contracts::{StorageResult, specification::RecipeSpecification};
use crate::models::recipe::Recipe;

pub trait RecipesStorage {
    fn add(&self, recipe: Recipe) -> impl Future<Output = StorageResult<()>>;
    fn get(&self, specification: RecipeSpecification) -> impl Future<Output = StorageResult<Option<Recipe>>>;
    fn list(&self) -> impl Future<Output = StorageResult<Vec<Recipe>>>;
    fn remove(&self, uuid: Uuid) -> impl Future<Output = StorageResult<()>>;
    fn update(&self, recipe: &Recipe) -> impl Future<Output = StorageResult<()>>;
}