use axum::{Json, Router, extract::State, routing::get};

use crate::users::{dto::UserDTO, errors::UserError, service::UserService};

pub fn router(service: UserService) -> Router {
    Router::new().route("/", get(get_users)).with_state(service)
}

async fn get_users(State(service): State<UserService>) -> Result<Json<Vec<UserDTO>>, UserError> {
    let users = service.get_users().await?;

    Ok(Json(users))
}
