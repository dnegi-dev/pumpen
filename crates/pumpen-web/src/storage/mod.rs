//! IndexedDB adapter. Owned by task #29.
//!
//! The adapter is thin: every decision (migration chain, soft delete, which records are live)
//! lives in `pumpen-core`. Screens go through `Repository<T>`; nothing outside this folder
//! touches IndexedDB (ADR 0003).

// The shell task wires this module in later; until then nothing uses it.
#![allow(dead_code, unused_imports)]

mod database;
mod error;
mod json;
mod repository;

pub use database::Database;
#[cfg(debug_assertions)]
pub use database::force_next_write_failure;
pub use error::StorageError;
pub use repository::IdbRepository;
