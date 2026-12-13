use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    routing::{delete, get, post},
};
use sea_orm::prelude::Uuid;

use crate::{
    auth::AuthenticatedUser,
    channels::{ChannelDTO, ChannelError, CreateServerChannelRequest, UpdateServerChannelRequest},
    servers::{
        dto::{
            AddServerMemberRequest, CreateMessageRequest, CreateServerRequest, MessageDTO,
            ServerDTO, ServerMemberDTO, UpdateServerRequest,
        },
        errors::ServerError,
        service::ServerService,
    },
};

pub fn router(service: ServerService) -> Router {
    Router::new()
        .route("/", get(list_servers).post(create_server))
        .route(
            "/{server_id}",
            get(get_server).patch(update_server).delete(delete_server),
        )
        .route("/{server_id}/members", get(list_members).post(add_member))
        .route(
            "/{server_id}/members/{target_user_id}",
            delete(remove_member),
        )
        .route(
            "/{server_id}/channels/{channel_id}/messages",
            post(create_message),
        )
        .route(
            "/{server_id}/channels",
            get(list_server_channels).post(create_server_channel),
        )
        .route(
            "/{server_id}/channels/{channel_id}",
            get(get_server_channel)
                .patch(update_server_channel)
                .delete(delete_server_channel),
        )
        .with_state(service)
}

async fn list_servers(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<ServerDTO>>, ServerError> {
    Ok(Json(service.list_servers(user.id).await?))
}

async fn create_server(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Json(input): Json<CreateServerRequest>,
) -> Result<Json<ServerDTO>, ServerError> {
    Ok(Json(service.create_server(user.id, input).await?))
}

async fn get_server(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<ServerDTO>, ServerError> {
    Ok(Json(service.get_server(user.id, server_id).await?))
}

async fn update_server(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(server_id): Path<Uuid>,
    Json(input): Json<UpdateServerRequest>,
) -> Result<Json<ServerDTO>, ServerError> {
    Ok(Json(
        service.update_server(user.id, server_id, input).await?,
    ))
}

async fn delete_server(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(server_id): Path<Uuid>,
) -> Result<(), ServerError> {
    service.delete_server(user.id, server_id).await?;
    Ok(())
}

async fn list_members(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<ServerMemberDTO>>, ServerError> {
    Ok(Json(service.list_members(user.id, server_id).await?))
}

async fn add_member(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(server_id): Path<Uuid>,
    Json(input): Json<AddServerMemberRequest>,
) -> Result<Json<ServerMemberDTO>, ServerError> {
    Ok(Json(service.add_member(user.id, server_id, input).await?))
}

async fn remove_member(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path((server_id, target_user_id)): Path<(Uuid, Uuid)>,
) -> Result<(), ServerError> {
    service
        .remove_member(user.id, server_id, target_user_id)
        .await?;
    Ok(())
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

async fn list_server_channels(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<ChannelDTO>>, ChannelError> {
    Ok(Json(
        service
            .channels
            .list_server_channels(user.id, server_id)
            .await?,
    ))
}

async fn create_server_channel(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(server_id): Path<Uuid>,
    Json(input): Json<CreateServerChannelRequest>,
) -> Result<Json<ChannelDTO>, ChannelError> {
    Ok(Json(
        service
            .channels
            .create_server_channel(user.id, server_id, input)
            .await?,
    ))
}

async fn get_server_channel(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path((server_id, channel_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ChannelDTO>, ChannelError> {
    Ok(Json(
        service
            .channels
            .get_server_channel(user.id, server_id, channel_id)
            .await?,
    ))
}

async fn update_server_channel(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path((server_id, channel_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateServerChannelRequest>,
) -> Result<Json<ChannelDTO>, ChannelError> {
    Ok(Json(
        service
            .channels
            .update_server_channel(user.id, server_id, channel_id, input)
            .await?,
    ))
}

async fn delete_server_channel(
    State(service): State<ServerService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path((server_id, channel_id)): Path<(Uuid, Uuid)>,
) -> Result<(), ChannelError> {
    service
        .channels
        .delete_server_channel(user.id, server_id, channel_id)
        .await?;
    Ok(())
}
