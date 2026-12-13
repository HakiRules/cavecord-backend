use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ChannelError {
    #[error("Database error")]
    Database(#[from] sea_orm::DbErr),

    #[error("Channel not found")]
    NotFound,

    #[error("User not found")]
    UserNotFound,

    #[error("Server not found")]
    ServerNotFound,

    #[error("Forbidden")]
    Forbidden,

    #[error("Server channels must have a text or voice type")]
    InvalidChannelType,

    #[error("At least one channel field must be provided")]
    EmptyUpdate,

    #[error("Invalid channel participants")]
    InvalidParticipants,

    #[error("User is already a channel participant")]
    AlreadyParticipant,
}

impl IntoResponse for ChannelError {
    fn into_response(self) -> Response {
        let status = match self {
            ChannelError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ChannelError::NotFound | ChannelError::UserNotFound | ChannelError::ServerNotFound => {
                StatusCode::NOT_FOUND
            }
            ChannelError::Forbidden => StatusCode::FORBIDDEN,
            ChannelError::InvalidParticipants
            | ChannelError::InvalidChannelType
            | ChannelError::EmptyUpdate => StatusCode::BAD_REQUEST,
            ChannelError::AlreadyParticipant => StatusCode::CONFLICT,
        };
        let body = Json(json!({ "error": self.to_string() }));
        (status, body).into_response()
    }
}
