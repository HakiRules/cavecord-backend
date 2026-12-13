use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("Database error")]
    Database(#[from] sea_orm::DbErr),

    #[error("Server not found")]
    ServerNotFound,

    #[error("Channel not found in server")]
    ChannelNotFound,

    #[error("User not found")]
    UserNotFound,

    #[error("Forbidden")]
    Forbidden,

    #[error("User is already a member of this server")]
    AlreadyMember,

    #[error("Server member not found")]
    MemberNotFound,

    #[error("At least one server field must be provided")]
    EmptyUpdate,
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let status = match self {
            ServerError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ServerError::ServerNotFound
            | ServerError::ChannelNotFound
            | ServerError::UserNotFound
            | ServerError::MemberNotFound => StatusCode::NOT_FOUND,
            ServerError::Forbidden => StatusCode::FORBIDDEN,
            ServerError::AlreadyMember => StatusCode::CONFLICT,
            ServerError::EmptyUpdate => StatusCode::BAD_REQUEST,
        };
        let body = Json(json!({ "error": self.to_string() }));
        (status, body).into_response()
    }
}
