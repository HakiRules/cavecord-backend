use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use sea_orm::prelude::Uuid;

use crate::users::{dto::UserDTO, errors::UserError, service::UserService};

pub fn router(service: UserService) -> Router {
    Router::new()
        .route("/", get(get_users))
        .route("/{id}", get(get_user))
        .with_state(service)
}

async fn get_users(State(service): State<UserService>) -> Result<Json<Vec<UserDTO>>, UserError> {
    let users = service.get_users().await?;

    Ok(Json(users))
}

async fn get_user(
    State(service): State<UserService>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserDTO>, UserError> {
    let user = service.get_user(id).await?.ok_or(UserError::NotFound)?;
    Ok(Json(user))
}
