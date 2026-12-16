use crate::{
    auth::{repository::SessionRepository, service::SessionService},
    users::{repository::UserRepository, service::UserService},
};
use axum::Router;
use axum::middleware as axum_middleware;
use sea_orm::DatabaseConnection;

pub(crate) mod dto;
mod errors;
pub mod middleware;
mod password_utilities;
mod repository;
mod routes;
mod service;
mod session_utilities;

pub(crate) use middleware::AuthenticatedUser;

pub fn routes(db: DatabaseConnection) -> Router {
    let user_repository = UserRepository::new(db.clone());
    let user_service = UserService::new(user_repository);

    let session_repository = SessionRepository::new(db);
    let session_service = SessionService::new(session_repository);

    routes::router(user_service, session_service)
}

pub(crate) fn protect_routes(router: Router, db: DatabaseConnection) -> Router {
    let session_repository = SessionRepository::new(db);
    let session_service = SessionService::new(session_repository);

    router.route_layer(axum_middleware::from_fn_with_state(
        session_service,
        middleware::require_auth,
    ))
}
