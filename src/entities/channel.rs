use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "channels")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub server_id: Uuid,
    #[sea_orm(belongs_to, from = "server_id", to = "id")]
    pub server: BelongsTo<super::server::Entity>,
    pub name: String,
    pub channel_type: String,
    pub position: i32,
    pub created_at: DateTimeWithTimeZone,
}

impl ActiveModelBehavior for ActiveModel {} //Do not remove even if empty
