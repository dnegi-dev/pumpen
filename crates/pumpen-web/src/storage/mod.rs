//! IndexedDB adapter. Owned by task #29.
//!
//! The adapter is thin: every decision (migration chain, soft delete, which records are live)
//! lives in `pumpen-core`. Screens go through `Repository<T>`; nothing outside this folder
//! touches IndexedDB (ADR 0003).

mod database;
mod error;
mod json;
mod repository;

pub use database::Database;
pub use error::StorageError;
pub use repository::IdbRepository;
