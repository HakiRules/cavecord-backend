use serde::Serialize;

#[derive(Serialize)]
pub struct UserDTO {
    pub id: String,
    pub username: String,
}
