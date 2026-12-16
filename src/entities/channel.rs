use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize, ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "channel_type")]
pub enum ChannelType {
    #[sea_orm(string_value = "text")]
    Text,
    #[sea_orm(string_value = "voice")]
    Voice,
    #[sea_orm(string_value = "direct_message")]
    DirectMessage,
    #[sea_orm(string_value = "group_direct_message")]
    GroupDirectMessage,
}

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "channels")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub server_id: Option<Uuid>,
    #[sea_orm(belongs_to, from = "server_id", to = "id")]
    pub server: BelongsTo<Option<super::server::Entity>>,
    pub name: Option<String>,
    pub channel_type: ChannelType,
    pub position: i32,
    pub created_at: DateTimeWithTimeZone,
    #[sea_orm(has_many)]
    pub messages: HasMany<super::message::Entity>,
    #[sea_orm(has_many)]
    pub participants: HasMany<super::channel_participant::Entity>,
}

impl ActiveModelBehavior for ActiveModel {} //Do not remove even if empty
