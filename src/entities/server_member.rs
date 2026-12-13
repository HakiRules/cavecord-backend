use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "server_members")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub server_id: Uuid,
    #[sea_orm(belongs_to, from = "server_id", to = "id")]
    pub server: BelongsTo<super::server::Entity>,
    pub user_id: Uuid,
    #[sea_orm(belongs_to, from = "user_id", to = "id")]
    pub user: BelongsTo<super::user::Entity>,
    pub joined_at: DateTimeWithTimeZone,
}

impl ActiveModelBehavior for ActiveModel {}
