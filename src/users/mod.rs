use axum::Router;
use sea_orm::DatabaseConnection;

use crate::users::{repository::UserRepository, service::UserService};

pub(crate) mod dto;
pub(crate) mod errors;
pub(crate) mod repository;
pub mod routes;
pub(crate) mod service;

pub fn routes(db: DatabaseConnection) -> Router {
    let repository = UserRepository::new(db);
    let service = UserService::new(repository);

    routes::router(service)
}
