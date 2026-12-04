use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserError {
    #[error("Database error")]
    Database(#[from] sea_orm::DbErr),

    #[error("User not found")]
    NotFound,

    #[error("Username taken")]
    UsernameTaken,
    #[error("Email taken")]
    EmailTaken,
}

impl IntoResponse for UserError {
    fn into_response(self) -> Response {
        let status = match self {
            UserError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            UserError::NotFound => StatusCode::NOT_FOUND,
            UserError::UsernameTaken => StatusCode::CONFLICT,
            UserError::EmailTaken => StatusCode::CONFLICT,
        };

        let body = Json(json!({
            "error": self.to_string()
        }));

        (status, body).into_response()
    }
}
