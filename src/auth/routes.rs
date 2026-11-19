use axum::{
    Json, Router,
    extract::State,
    routing::{get, post},
};

use crate::users::dto::CreateUserInput;
use crate::users::service::UserService;
use crate::{
    auth::{dto::RegisterRequest, password_utilities::hash_password},
    users::{dto::UserDTO, errors::UserError},
};

pub fn router(service: UserService) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(get_me))
        .route("/logout", post(logout))
        .with_state(service)
}

async fn register(
    State(service): State<UserService>,
    axum::Json(body): Json<RegisterRequest>,
) -> Result<Json<UserDTO>, UserError> {
    let password_hash = hash_password(&body.password).expect("Error hashing");
    let user_dto = service
        .create_user(CreateUserInput {
            username: body.username,
            email: body.email,
            password_hash,
        })
        .await?;
    Ok(Json(user_dto))
}

async fn login() {}

async fn get_me() {}

async fn logout() {}
