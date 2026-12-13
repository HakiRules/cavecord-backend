use sea_orm::prelude::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::channel::ChannelType;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateDirectMessageRequest {
    pub user_ids: Vec<Uuid>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddChannelParticipantRequest {
    pub user_id: Uuid,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateChannelMessageRequest {
    pub content: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateChannelMessageRequest {
    pub content: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateServerChannelRequest {
    pub name: String,
    pub channel_type: ChannelType,
    pub position: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateServerChannelRequest {
    pub name: Option<String>,
    pub position: Option<i32>,
}

#[derive(Serialize)]
pub struct ChannelDTO {
    pub id: Uuid,
    pub server_id: Option<Uuid>,
    pub name: Option<String>,
    pub channel_type: ChannelType,
    pub position: i32,
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Serialize)]
pub struct ChannelParticipantDTO {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Serialize)]
pub struct ChannelMessageDTO {
    pub id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub channel_id: Uuid,
    pub created_at: DateTimeWithTimeZone,
    pub edited_at: DateTimeWithTimeZone,
}
