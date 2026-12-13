use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, TransactionTrait,
    prelude::Uuid,
};

use crate::entities::{channel, message, server, server_member, user};

#[derive(Clone)]
pub struct ServerRepository {
    db: DatabaseConnection,
}

impl ServerRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn create_server_with_owner(
        &self,
        server_model: server::ActiveModel,
        owner_id: Uuid,
        joined_at: sea_orm::prelude::DateTimeWithTimeZone,
    ) -> Result<server::Model, sea_orm::DbErr> {
        let txn = self.db.begin().await?;
        let server = server::Entity::insert(server_model)
            .exec_with_returning(&txn)
            .await?;

        let member = server_member::ActiveModel {
            id: Set(Uuid::new_v4()),
            server_id: Set(server.id),
            user_id: Set(owner_id),
            joined_at: Set(joined_at),
            ..Default::default()
        };
        server_member::Entity::insert(member).exec(&txn).await?;
        txn.commit().await?;

        Ok(server)
    }

    pub async fn find_owner_id(&self, server_id: Uuid) -> Result<Option<Uuid>, sea_orm::DbErr> {
        Ok(server::Entity::find_by_id(server_id)
            .one(&self.db)
            .await?
            .map(|server| server.owner_id))
    }

    pub async fn user_exists(&self, user_id: Uuid) -> Result<bool, sea_orm::DbErr> {
        Ok(user::Entity::find_by_id(user_id)
            .one(&self.db)
            .await?
            .is_some())
    }

    pub async fn is_member(&self, server_id: Uuid, user_id: Uuid) -> Result<bool, sea_orm::DbErr> {
        Ok(server_member::Entity::find()
            .filter(server_member::Column::ServerId.eq(server_id))
            .filter(server_member::Column::UserId.eq(user_id))
            .one(&self.db)
            .await?
            .is_some())
    }

    pub async fn add_member(
        &self,
        member_model: server_member::ActiveModel,
    ) -> Result<server_member::Model, sea_orm::DbErr> {
        server_member::Entity::insert(member_model)
            .exec_with_returning(&self.db)
            .await
    }

    pub async fn channel_belongs_to_server(
        &self,
        server_id: Uuid,
        channel_id: Uuid,
    ) -> Result<bool, sea_orm::DbErr> {
        Ok(channel::Entity::find_by_id(channel_id)
            .one(&self.db)
            .await?
            .map(|channel| channel.server_id == Some(server_id))
            .unwrap_or(false))
    }

    pub async fn create_message(
        &self,
        message_model: message::ActiveModel,
    ) -> Result<message::Model, sea_orm::DbErr> {
        message::Entity::insert(message_model)
            .exec_with_returning(&self.db)
            .await
    }
}
