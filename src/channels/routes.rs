use axum::{
    Extension, Json, Router,
    extract::{Path, State},
    routing::{delete, get, post},
};
use sea_orm::prelude::Uuid;

use crate::{
    auth::AuthenticatedUser,
    channels::{
        dto::{
            AddChannelParticipantRequest, ChannelDTO, ChannelMessageDTO, ChannelParticipantDTO,
            CreateChannelMessageRequest, CreateDirectMessageRequest, UpdateChannelMessageRequest,
        },
        errors::ChannelError,
        service::ChannelService,
    },
};

pub fn router(service: ChannelService) -> Router {
    Router::new()
        .route("/", get(list_channels))
        .route("/direct-messages", post(create_direct_message))
        .route("/{channel_id}", get(get_channel))
        .route(
            "/{channel_id}/participants",
            get(list_participants).post(add_participant),
        )
        .route("/{channel_id}/participants/me", delete(leave_channel))
        .route(
            "/{channel_id}/messages",
            get(list_messages).post(create_message),
        )
        .route(
            "/{channel_id}/messages/{message_id}",
            get(get_message)
                .patch(update_message)
                .delete(delete_message),
        )
        .with_state(service)
}

async fn list_channels(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<ChannelDTO>>, ChannelError> {
    Ok(Json(service.list_channels(user.id).await?))
}

async fn create_direct_message(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Json(input): Json<CreateDirectMessageRequest>,
) -> Result<Json<ChannelDTO>, ChannelError> {
    Ok(Json(service.create_direct_message(user.id, input).await?))
}

async fn get_channel(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(channel_id): Path<Uuid>,
) -> Result<Json<ChannelDTO>, ChannelError> {
    Ok(Json(service.get_channel(user.id, channel_id).await?))
}

async fn list_participants(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(channel_id): Path<Uuid>,
) -> Result<Json<Vec<ChannelParticipantDTO>>, ChannelError> {
    Ok(Json(service.list_participants(user.id, channel_id).await?))
}

async fn add_participant(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(channel_id): Path<Uuid>,
    Json(input): Json<AddChannelParticipantRequest>,
) -> Result<Json<ChannelParticipantDTO>, ChannelError> {
    Ok(Json(
        service.add_participant(user.id, channel_id, input).await?,
    ))
}

async fn leave_channel(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(channel_id): Path<Uuid>,
) -> Result<(), ChannelError> {
    service.leave_channel(user.id, channel_id).await?;
    Ok(())
}

async fn list_messages(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(channel_id): Path<Uuid>,
) -> Result<Json<Vec<ChannelMessageDTO>>, ChannelError> {
    Ok(Json(service.list_messages(user.id, channel_id).await?))
}

async fn get_message(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path((channel_id, message_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ChannelMessageDTO>, ChannelError> {
    Ok(Json(
        service.get_message(user.id, channel_id, message_id).await?,
    ))
}

async fn create_message(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path(channel_id): Path<Uuid>,
    Json(input): Json<CreateChannelMessageRequest>,
) -> Result<Json<ChannelMessageDTO>, ChannelError> {
    Ok(Json(
        service.create_message(user.id, channel_id, input).await?,
    ))
}

async fn update_message(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path((channel_id, message_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateChannelMessageRequest>,
) -> Result<Json<ChannelMessageDTO>, ChannelError> {
    Ok(Json(
        service
            .update_message(user.id, channel_id, message_id, input)
            .await?,
    ))
}

async fn delete_message(
    State(service): State<ChannelService>,
    Extension(user): Extension<AuthenticatedUser>,
    Path((channel_id, message_id)): Path<(Uuid, Uuid)>,
) -> Result<(), ChannelError> {
    service
        .delete_message(user.id, channel_id, message_id)
        .await?;
    Ok(())
}
