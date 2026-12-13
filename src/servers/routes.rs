use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    routing::post,
};
use sea_orm::prelude::Uuid;

use crate::{
    auth::AuthenticatedUser,
    servers::{
        dto::{
            AddServerMemberRequest, CreateMessageRequest, CreateServerRequest, MessageDTO,
            ServerDTO, ServerMemberDTO,
        },
        errors::ServerError,
        service::ServerService,
    },
};

pub fn router(service: ServerService) -> Router {
    Router::new()
        .route("/", post(create_server))
        .route("/{server_id}/members", post(add_member))
        .route(
            "/{server_id}/channels/{channel_id}/messages",
            post(create_message),
        )
        .with_state(service)
}

async fn create_server(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Json(input): Json<CreateServerRequest>,
) -> Result<Json<ServerDTO>, ServerError> {
    Ok(Json(service.create_server(user.id, input).await?))
}

async fn add_member(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(server_id): Path<Uuid>,
    Json(input): Json<AddServerMemberRequest>,
) -> Result<Json<ServerMemberDTO>, ServerError> {
    Ok(Json(service.add_member(user.id, server_id, input).await?))
}

async fn create_message(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path((server_id, channel_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<CreateMessageRequest>,
) -> Result<Json<MessageDTO>, ServerError> {
    Ok(Json(
        service
            .create_message(user.id, server_id, channel_id, input)
            .await?,
    ))
}
