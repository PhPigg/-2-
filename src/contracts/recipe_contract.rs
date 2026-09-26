use std::future::Future;

use uuid::Uuid;

use crate::models::recipe::Recipe;

pub trait RecipesStorage {
    fn add(&self, recipe: &Recipe) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;

    fn get(
        &self,
        uuid: Uuid,
    ) -> impl Future<Output = Result<Option<Recipe>, Box<dyn std::error::Error>>>;

    fn remove(&self, uuid: Uuid) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;

    fn update(
        &self,
        recipe: &Recipe,
    ) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;
}
