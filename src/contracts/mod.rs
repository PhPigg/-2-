pub mod cooking_contract;
pub mod dish_contract;
pub mod product_contract;
pub mod recipe_contract;
pub mod specification;

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("database.connection_error")]
    ConnectionError,

    #[error("database.no_changed_entries_error")]
    NoChangedEntriesError,

    #[error("database.entry_mapping_error")]
    EntryMappingError,
}

pub type StorageResult<T> = Result<T, DatabaseError>;