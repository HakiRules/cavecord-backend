use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

use crate::users::errors::UserError;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("Database error")]
    Database(#[from] sea_orm::DbErr),

    #[error("Password verification failed")]
    PasswordHash,

    #[error("Session not found")]
    NotFound,

    #[error("Authentication error")]
    Authentication,

    #[error(transparent)]
    User(#[from] UserError),

    #[error("Failed to build session cookie header")]
    CookieHeader(#[from] axum::http::header::InvalidHeaderValue),
}

impl IntoResponse for SessionError {
    fn into_response(self) -> Response {
        let status = match self {
            SessionError::User(UserError::Database(_)) => StatusCode::INTERNAL_SERVER_ERROR,
            SessionError::User(UserError::NotFound) => StatusCode::NOT_FOUND,
            SessionError::User(UserError::UsernameTaken) => StatusCode::CONFLICT,
            SessionError::User(UserError::EmailTaken) => StatusCode::CONFLICT,
            SessionError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            SessionError::PasswordHash => StatusCode::INTERNAL_SERVER_ERROR,
            SessionError::NotFound => StatusCode::NOT_FOUND,
            SessionError::Authentication => StatusCode::UNAUTHORIZED,
            SessionError::CookieHeader(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let body = Json(json!({
            "error": self.to_string()
        }));

        (status, body).into_response()
    }
}
