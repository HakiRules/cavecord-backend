use axum::Router;
use sea_orm::DatabaseConnection;

use crate::users::{repository::UserRepository, service::UserService};

mod dto;
mod errors;
mod repository;
pub mod routes;
mod service;

pub fn routes(db: DatabaseConnection) -> Router {
    let repository = UserRepository::new(db);
    let service = UserService::new(repository);

    routes::router(service)
}
