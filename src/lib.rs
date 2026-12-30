//! LSCS Core: who the members and officers are, and which position each officer holds.

pub mod access;
pub mod app;
pub mod apps;
pub mod auth;
pub mod catalog;
pub mod deputies;
pub mod directory;
pub mod history;
pub mod imports;
pub mod logs;
pub mod members;
pub mod officers;
pub mod people;
pub mod roles;
pub mod sheet;
pub mod tools;
pub mod years;

pub static MIGRATIONS: sqlx::migrate::Migrator = sqlx::migrate!();
