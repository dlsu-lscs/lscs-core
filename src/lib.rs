//! LSCS Core: who the officers are and which position each one holds.

pub mod catalog;
pub mod import;
pub mod years;

pub static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!();
