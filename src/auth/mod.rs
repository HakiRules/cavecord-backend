use crate::{
    auth::{repository::SessionRepository, service::SessionService},
    users::{repository::UserRepository, service::UserService},
};
use axum::Router;
use sea_orm::DatabaseConnection;

mod dto;
mod errors;
mod middleware;
mod password_utilities;
mod repository;
mod routes;
mod service;
mod session_utilities;

pub fn routes(db: DatabaseConnection) -> Router {
    let user_repository = UserRepository::new(db.clone());
    let user_service = UserService::new(user_repository);

    let session_repository = SessionRepository::new(db);
    let session_service = SessionService::new(session_repository);

    routes::router(user_service, session_service)
}
