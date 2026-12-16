use sea_orm::prelude::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateServerRequest {
    pub name: String,
    pub icon_url: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AddServerMemberRequest {
    pub user_id: Uuid,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateMessageRequest {
    pub content: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateServerRequest {
    pub name: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ServerDTO {
    pub id: Uuid,
    pub name: String,
    pub owner_id: Uuid,
    pub icon_url: String,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Serialize, ToSchema)]
pub struct ServerMemberDTO {
    pub id: Uuid,
    pub server_id: Uuid,
    pub user_id: Uuid,
    #[schema(value_type = String, format = DateTime)]
    pub joined_at: DateTimeWithTimeZone,
}

#[derive(Serialize, ToSchema)]
pub struct MessageDTO {
    pub id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub channel_id: Uuid,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTimeWithTimeZone,
    #[schema(value_type = String, format = DateTime)]
    pub edited_at: DateTimeWithTimeZone,
}
