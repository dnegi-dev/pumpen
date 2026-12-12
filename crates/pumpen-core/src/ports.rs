//! Clock, id and repository ports. Owned by task #19.

use crate::record::{Record, RecordId, Timestamp};

/// Source of the current time.
pub trait Clock {
    fn now(&self) -> Timestamp;
}

/// Source of fresh record ids.
pub trait IdSource {
    fn new_id(&self) -> RecordId;
}

/// Failure of a storage operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// No record with this id.
    NotFound(RecordId),
    /// The backing store failed.
    Backend(String),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::NotFound(id) => write!(f, "record not found: {}", id.as_str()),
            StoreError::Backend(msg) => write!(f, "storage error: {msg}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// Storage of one record type.
#[allow(async_fn_in_trait)]
pub trait Repository<T: Record> {
    /// The record with this id, soft-deleted or not.
    async fn get(&self, id: &RecordId) -> Result<Option<T>, StoreError>;
    /// Live records only.
    async fn list(&self) -> Result<Vec<T>, StoreError>;
    /// All records, soft-deleted included.
    async fn list_all(&self) -> Result<Vec<T>, StoreError>;
    /// Inserts or replaces the record by its id.
    async fn put(&self, record: &T) -> Result<(), StoreError>;
    /// Soft-deletes a record at `now`.
    async fn soft_delete(&self, id: &RecordId, now: Timestamp) -> Result<(), StoreError>;
    /// Removes soft-deleted records for good ("Clean up"); returns how many.
    async fn purge_deleted(&self) -> Result<usize, StoreError>;
}
