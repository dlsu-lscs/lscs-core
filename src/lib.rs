//! LSCS Core: who the members and officers are, and which position each officer holds.

pub mod catalog;
pub mod members;
pub mod officers;
pub mod sheet;
pub mod years;

pub static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!();
