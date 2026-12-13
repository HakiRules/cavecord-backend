use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "servers")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub name: String,
    pub owner_id: Uuid,
    #[sea_orm(belongs_to, from = "owner_id", to = "id")]
    pub owner: BelongsTo<super::user::Entity>,
    pub icon_url: String,
    pub created_at: DateTimeWithTimeZone,
    #[sea_orm(has_many)]
    pub channels: HasMany<super::channel::Entity>,
    #[sea_orm(has_many)]
    pub members: HasMany<super::server_member::Entity>,
}

impl ActiveModelBehavior for ActiveModel {} //Do not remove even if empty
