use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
    TransactionTrait, prelude::Uuid,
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

    pub async fn find_server(
        &self,
        server_id: Uuid,
    ) -> Result<Option<server::Model>, sea_orm::DbErr> {
        server::Entity::find_by_id(server_id).one(&self.db).await
    }

    pub async fn find_servers_for_member(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<server::Model>, sea_orm::DbErr> {
        let memberships = server_member::Entity::find()
            .filter(server_member::Column::UserId.eq(user_id))
            .all(&self.db)
            .await?;
        let server_ids: Vec<Uuid> = memberships
            .into_iter()
            .map(|membership| membership.server_id)
            .collect();
        if server_ids.is_empty() {
            return Ok(Vec::new());
        }

        server::Entity::find()
            .filter(server::Column::Id.is_in(server_ids))
            .all(&self.db)
            .await
    }

    pub async fn find_members(
        &self,
        server_id: Uuid,
    ) -> Result<Vec<server_member::Model>, sea_orm::DbErr> {
        server_member::Entity::find()
            .filter(server_member::Column::ServerId.eq(server_id))
            .all(&self.db)
            .await
    }

    pub async fn find_member(
        &self,
        server_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<server_member::Model>, sea_orm::DbErr> {
        server_member::Entity::find()
            .filter(server_member::Column::ServerId.eq(server_id))
            .filter(server_member::Column::UserId.eq(user_id))
            .one(&self.db)
            .await
    }

    pub async fn update_server(
        &self,
        server_model: server::ActiveModel,
    ) -> Result<server::Model, sea_orm::DbErr> {
        server_model.update(&self.db).await
    }

    pub async fn remove_member(&self, member_id: Uuid) -> Result<(), sea_orm::DbErr> {
        server_member::Entity::delete_by_id(member_id)
            .exec(&self.db)
            .await?;
        Ok(())
    }

    pub async fn delete_server_cascade(&self, server_id: Uuid) -> Result<(), sea_orm::DbErr> {
        let txn = self.db.begin().await?;
        let channels = channel::Entity::find()
            .filter(channel::Column::ServerId.eq(Some(server_id)))
            .all(&txn)
            .await?;
        let channel_ids: Vec<Uuid> = channels.into_iter().map(|channel| channel.id).collect();
        if !channel_ids.is_empty() {
            message::Entity::delete_many()
                .filter(message::Column::ChannelId.is_in(channel_ids))
                .exec(&txn)
                .await?;
        }

        channel::Entity::delete_many()
            .filter(channel::Column::ServerId.eq(Some(server_id)))
            .exec(&txn)
            .await?;
        server::Entity::delete_by_id(server_id).exec(&txn).await?;
        txn.commit().await?;
        Ok(())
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
