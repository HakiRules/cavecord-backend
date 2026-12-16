use sea_orm::prelude::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::entities::channel::ChannelType;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateDirectMessageRequest {
    pub user_ids: Vec<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AddChannelParticipantRequest {
    pub user_id: Uuid,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateChannelMessageRequest {
    pub content: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateChannelMessageRequest {
    pub content: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateServerChannelRequest {
    pub name: String,
    pub channel_type: ChannelType,
    pub position: i32,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateServerChannelRequest {
    pub name: Option<String>,
    pub position: Option<i32>,
}

#[derive(Serialize, ToSchema)]
pub struct ChannelDTO {
    pub id: Uuid,
    pub server_id: Option<Uuid>,
    pub name: Option<String>,
    pub channel_type: ChannelType,
    pub position: i32,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Serialize, ToSchema)]
pub struct ChannelParticipantDTO {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Serialize, ToSchema)]
pub struct ChannelMessageDTO {
    pub id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub channel_id: Uuid,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTimeWithTimeZone,
    #[schema(value_type = String, format = DateTime)]
    pub edited_at: DateTimeWithTimeZone,
}
