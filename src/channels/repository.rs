use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
    QueryOrder, TransactionTrait, prelude::Uuid,
};

use crate::entities::{channel, channel_participant, message, server_member, user};

#[derive(Clone)]
pub struct ChannelRepository {
    db: DatabaseConnection,
}

impl ChannelRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn find_channel(
        &self,
        channel_id: Uuid,
    ) -> Result<Option<channel::Model>, sea_orm::DbErr> {
        channel::Entity::find_by_id(channel_id).one(&self.db).await
    }

    pub async fn find_server_channels(
        &self,
        server_id: Uuid,
    ) -> Result<Vec<channel::Model>, sea_orm::DbErr> {
        channel::Entity::find()
            .filter(channel::Column::ServerId.eq(Some(server_id)))
            .all(&self.db)
            .await
    }

    pub async fn find_server_owner_id(
        &self,
        server_id: Uuid,
    ) -> Result<Option<Uuid>, sea_orm::DbErr> {
        Ok(crate::entities::server::Entity::find_by_id(server_id)
            .one(&self.db)
            .await?
            .map(|server| server.owner_id))
    }

    pub async fn create_server_channel(
        &self,
        channel_model: channel::ActiveModel,
    ) -> Result<channel::Model, sea_orm::DbErr> {
        channel::Entity::insert(channel_model)
            .exec_with_returning(&self.db)
            .await
    }

    pub async fn find_user_channels(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<channel::Model>, sea_orm::DbErr> {
        let memberships = server_member::Entity::find()
            .filter(server_member::Column::UserId.eq(user_id))
            .all(&self.db)
            .await?;
        let server_ids: Vec<Uuid> = memberships
            .into_iter()
            .map(|membership| membership.server_id)
            .collect();

        let participants = channel_participant::Entity::find()
            .filter(channel_participant::Column::UserId.eq(user_id))
            .all(&self.db)
            .await?;
        let participant_channel_ids: Vec<Uuid> = participants
            .into_iter()
            .map(|participant| participant.channel_id)
            .collect();

        let mut channels = Vec::new();
        if !server_ids.is_empty() {
            channels.extend(
                channel::Entity::find()
                    .filter(channel::Column::ServerId.is_in(server_ids))
                    .all(&self.db)
                    .await?,
            );
        }
        if !participant_channel_ids.is_empty() {
            channels.extend(
                channel::Entity::find()
                    .filter(channel::Column::Id.is_in(participant_channel_ids))
                    .filter(channel::Column::ServerId.is_null())
                    .all(&self.db)
                    .await?,
            );
        }

        channels.sort_by_key(|channel| channel.id);
        channels.dedup_by_key(|channel| channel.id);
        Ok(channels)
    }

    pub async fn is_user_participant(
        &self,
        channel_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, sea_orm::DbErr> {
        Ok(channel_participant::Entity::find()
            .filter(channel_participant::Column::ChannelId.eq(channel_id))
            .filter(channel_participant::Column::UserId.eq(user_id))
            .one(&self.db)
            .await?
            .is_some())
    }

    pub async fn is_server_member(
        &self,
        server_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, sea_orm::DbErr> {
        Ok(server_member::Entity::find()
            .filter(server_member::Column::ServerId.eq(server_id))
            .filter(server_member::Column::UserId.eq(user_id))
            .one(&self.db)
            .await?
            .is_some())
    }

    pub async fn user_exists(&self, user_id: Uuid) -> Result<bool, sea_orm::DbErr> {
        Ok(user::Entity::find_by_id(user_id)
            .one(&self.db)
            .await?
            .is_some())
    }

    pub async fn create_direct_message(
        &self,
        channel_model: channel::ActiveModel,
        participant_models: Vec<channel_participant::ActiveModel>,
    ) -> Result<channel::Model, sea_orm::DbErr> {
        let txn = self.db.begin().await?;
        let channel = channel::Entity::insert(channel_model)
            .exec_with_returning(&txn)
            .await?;
        for participant in participant_models {
            let mut participant = participant;
            participant.channel_id = Set(channel.id);
            channel_participant::Entity::insert(participant)
                .exec(&txn)
                .await?;
        }
        txn.commit().await?;
        Ok(channel)
    }

    pub async fn add_participant_to_group(
        &self,
        channel_model: channel::ActiveModel,
        participant_model: channel_participant::ActiveModel,
    ) -> Result<channel_participant::Model, sea_orm::DbErr> {
        let txn = self.db.begin().await?;
        channel_model.update(&txn).await?;
        let participant = channel_participant::Entity::insert(participant_model)
            .exec_with_returning(&txn)
            .await?;
        txn.commit().await?;
        Ok(participant)
    }

    pub async fn find_participants(
        &self,
        channel_id: Uuid,
    ) -> Result<Vec<channel_participant::Model>, sea_orm::DbErr> {
        channel_participant::Entity::find()
            .filter(channel_participant::Column::ChannelId.eq(channel_id))
            .all(&self.db)
            .await
    }

    pub async fn remove_participant(&self, participant_id: Uuid) -> Result<(), sea_orm::DbErr> {
        channel_participant::Entity::delete_by_id(participant_id)
            .exec(&self.db)
            .await?;
        Ok(())
    }

    pub async fn find_user_participant(
        &self,
        channel_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<channel_participant::Model>, sea_orm::DbErr> {
        channel_participant::Entity::find()
            .filter(channel_participant::Column::ChannelId.eq(channel_id))
            .filter(channel_participant::Column::UserId.eq(user_id))
            .one(&self.db)
            .await
    }

    pub async fn is_server_owner(
        &self,
        server_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, sea_orm::DbErr> {
        Ok(crate::entities::server::Entity::find_by_id(server_id)
            .one(&self.db)
            .await?
            .map(|server| server.owner_id == user_id)
            .unwrap_or(false))
    }

    pub async fn update_channel(
        &self,
        channel_model: channel::ActiveModel,
    ) -> Result<channel::Model, sea_orm::DbErr> {
        channel_model.update(&self.db).await
    }

    pub async fn delete_channel(&self, channel_id: Uuid) -> Result<(), sea_orm::DbErr> {
        let txn = self.db.begin().await?;
        message::Entity::delete_many()
            .filter(message::Column::ChannelId.eq(channel_id))
            .exec(&txn)
            .await?;
        channel::Entity::delete_by_id(channel_id).exec(&txn).await?;
        txn.commit().await?;
        Ok(())
    }

    pub async fn create_message(
        &self,
        message_model: message::ActiveModel,
    ) -> Result<message::Model, sea_orm::DbErr> {
        message::Entity::insert(message_model)
            .exec_with_returning(&self.db)
            .await
    }

    pub async fn find_messages(
        &self,
        channel_id: Uuid,
    ) -> Result<Vec<message::Model>, sea_orm::DbErr> {
        message::Entity::find()
            .filter(message::Column::ChannelId.eq(channel_id))
            .order_by_asc(message::Column::CreatedAt)
            .all(&self.db)
            .await
    }

    pub async fn find_message(
        &self,
        channel_id: Uuid,
        message_id: Uuid,
    ) -> Result<Option<message::Model>, sea_orm::DbErr> {
        message::Entity::find_by_id(message_id)
            .filter(message::Column::ChannelId.eq(channel_id))
            .one(&self.db)
            .await
    }

    pub async fn update_message(
        &self,
        message_model: message::ActiveModel,
    ) -> Result<message::Model, sea_orm::DbErr> {
        message_model.update(&self.db).await
    }

    pub async fn delete_message(&self, message_id: Uuid) -> Result<(), sea_orm::DbErr> {
        message::Entity::delete_by_id(message_id)
            .exec(&self.db)
            .await?;
        Ok(())
    }
}
