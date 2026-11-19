use crate::users::{repository::UserRepository, service::UserService};
use axum::Router;
use sea_orm::DatabaseConnection;

mod dto;
mod password_utilities;
mod routes;
mod session_utilities;

pub fn routes(db: DatabaseConnection) -> Router {
    let repository = UserRepository::new(db);
    let service = UserService::new(repository);

    routes::router(service)
}
