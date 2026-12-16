//! Storage failures.

use pumpen_core::migration::MigrationError;
use pumpen_core::ports::StoreError;

/// Failure of an IndexedDB operation.
#[derive(Debug, Clone, PartialEq)]
pub enum StorageError {
    /// IndexedDB or the browser refused an operation.
    Idb(String),
    /// A record is not valid JSON or does not fit its type.
    Json(String),
    /// The stored data could not be converted to the current format.
    Migration(MigrationError),
    /// A transaction was aborted; nothing of it was written.
    Aborted,
    /// Data named a store that does not exist.
    UnknownStore(String),
    /// Another open page of the app keeps the database open; nothing was deleted.
    Blocked,
    /// A failure forced by a debug build to test the safety copy.
    #[cfg(debug_assertions)]
    Forced,
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::Idb(m) => write!(f, "IndexedDB error: {m}"),
            StorageError::Json(m) => write!(f, "record format error: {m}"),
            StorageError::Migration(e) => write!(f, "{e}"),
            StorageError::Aborted => write!(f, "transaction aborted"),
            StorageError::UnknownStore(s) => write!(f, "unknown store: {s}"),
            StorageError::Blocked => write!(
                f,
                "another open page of pumpen is still using the data; close every other pumpen tab or window, then reload this page"
            ),
            #[cfg(debug_assertions)]
            StorageError::Forced => write!(f, "forced failure"),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<idb::Error> for StorageError {
    fn from(e: idb::Error) -> Self {
        StorageError::Idb(e.to_string())
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(e: serde_json::Error) -> Self {
        StorageError::Json(e.to_string())
    }
}

impl From<MigrationError> for StorageError {
    fn from(e: MigrationError) -> Self {
        StorageError::Migration(e)
    }
}

impl From<StorageError> for StoreError {
    fn from(e: StorageError) -> Self {
        StoreError::Backend(e.to_string())
    }
}
