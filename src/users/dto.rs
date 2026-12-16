use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
pub struct UserDTO {
    pub id: Uuid,
    pub username: String,
}

#[derive(Serialize)]
pub struct CreateUserInput {
    pub username: String,
    pub email: String,
    pub password_hash: String,
}

pub struct AuthUser {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
}
