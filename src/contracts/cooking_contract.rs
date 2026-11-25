use std::future::Future;

use uuid::Uuid;

use crate::contracts::specification::SqlSpecification;
use crate::models::cooking::Cooking;

pub trait CookingsStorage {
    fn add(&self, cooking: Cooking)
        -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;

    fn get(
        &self,
        uuid: Uuid,
    ) -> impl Future<Output = Result<Option<Cooking>, Box<dyn std::error::Error>>>;

    fn find_by_spec<S: SqlSpecification>(
        &self,
        spec: &S,
    ) -> impl Future<Output = Result<Vec<Cooking>, Box<dyn std::error::Error>>>;

    fn remove(&self, uuid: Uuid) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;

    fn update(
        &self,
        cooking: &Cooking,
    ) -> impl Future<Output = Result<(), Box<dyn std::error::Error>>>;
}
