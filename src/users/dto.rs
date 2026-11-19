use serde::Serialize;

#[derive(Serialize)]
pub struct UserDTO {
    pub id: String,
    pub username: String,
}

#[derive(Serialize)]
pub struct CreateUserInput {
    pub username: String,
    pub email: String,
    pub password_hash: String,
}
