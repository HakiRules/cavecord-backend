use axum::Router;
use sea_orm::DatabaseConnection;

use crate::servers::{repository::ServerRepository, service::ServerService};

mod dto;
mod errors;
mod repository;
mod routes;
mod service;

pub fn routes(db: DatabaseConnection) -> Router {
    let repository = ServerRepository::new(db);
    let service = ServerService::new(repository);

    routes::router(service)
}
