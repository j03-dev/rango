#[macro_use]
extern crate rocket;

mod app;
pub mod config;
pub mod error;
pub mod models;
pub mod routes;

pub use app::configure;
