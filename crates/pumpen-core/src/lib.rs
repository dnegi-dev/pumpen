//! Pure domain crate of pumpen: rules, records and ports. No browser or UI code (ADR 0001).
//!
//! Every module below is owned by one task and starts empty; see `docs/tasks/v0.1-plan.md`.

pub mod adapt;
pub mod backup;
pub mod catalog;
pub mod cleanup;
pub mod csv;
pub mod exercise;
pub mod exercise_catalog;
pub mod geocode;
pub mod gym;
pub mod kinds;
pub mod logging;
pub mod machine;
pub mod memory;
pub mod migration;
pub mod muscle;
pub mod person;
pub mod plan;
pub mod ports;
pub mod progression;
pub mod qr;
pub mod quick;
pub mod record;
pub mod settings;
pub mod stats;
pub mod testing;
pub mod today;
pub mod trends;
pub mod units;
pub mod week_template;
pub mod weights;
pub mod workout;
pub mod workout_type;
