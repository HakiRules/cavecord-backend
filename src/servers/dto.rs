use sea_orm::prelude::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateServerRequest {
    pub name: String,
    pub icon_url: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddServerMemberRequest {
    pub user_id: Uuid,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateMessageRequest {
    pub content: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateServerRequest {
    pub name: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Serialize)]
pub struct ServerDTO {
    pub id: Uuid,
    pub name: String,
    pub owner_id: Uuid,
    pub icon_url: String,
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Serialize)]
pub struct ServerMemberDTO {
    pub id: Uuid,
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub joined_at: DateTimeWithTimeZone,
}

#[derive(Serialize)]
pub struct MessageDTO {
    pub id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub channel_id: Uuid,
    pub created_at: DateTimeWithTimeZone,
    pub edited_at: DateTimeWithTimeZone,
}
