use chrono::Utc;
use sea_orm::{ActiveValue::Set, DbErr, RuntimeErr, prelude::Uuid};

use crate::{
    channels::{
        dto::{
            AddChannelParticipantRequest, ChannelDTO, ChannelMessageDTO, ChannelParticipantDTO,
            CreateChannelMessageRequest, CreateDirectMessageRequest, CreateServerChannelRequest,
            UpdateChannelMessageRequest, UpdateServerChannelRequest,
        },
        errors::ChannelError,
        repository::ChannelRepository,
    },
    entities::{channel, channel::ChannelType, channel_participant, message},
};

#[derive(Clone)]
pub struct ChannelService {
    repository: ChannelRepository,
}

impl ChannelService {
    pub fn new(repository: ChannelRepository) -> Self {
        Self { repository }
    }

    pub async fn list_channels(&self, user_id: Uuid) -> Result<Vec<ChannelDTO>, ChannelError> {
        Ok(self
            .repository
            .find_user_channels(user_id)
            .await?
            .into_iter()
            .map(channel_dto)
            .collect())
    }

    pub async fn get_channel(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
    ) -> Result<ChannelDTO, ChannelError> {
        let channel = self.require_access(user_id, channel_id).await?;
        Ok(channel_dto(channel))
    }

    pub async fn list_server_channels(
        &self,
        user_id: Uuid,
        server_id: Uuid,
    ) -> Result<Vec<ChannelDTO>, ChannelError> {
        self.require_server_member(user_id, server_id).await?;
        Ok(self
            .repository
            .find_server_channels(server_id)
            .await?
            .into_iter()
            .map(channel_dto)
            .collect())
    }

    pub async fn get_server_channel(
        &self,
        user_id: Uuid,
        server_id: Uuid,
        channel_id: Uuid,
    ) -> Result<ChannelDTO, ChannelError> {
        self.require_server_member(user_id, server_id).await?;
        let channel = self
            .repository
            .find_channel(channel_id)
            .await?
            .filter(|channel| channel.server_id == Some(server_id))
            .ok_or(ChannelError::NotFound)?;
        Ok(channel_dto(channel))
    }

    pub async fn create_server_channel(
        &self,
        user_id: Uuid,
        server_id: Uuid,
        input: CreateServerChannelRequest,
    ) -> Result<ChannelDTO, ChannelError> {
        self.require_server_owner(user_id, server_id).await?;
        if !matches!(input.channel_type, ChannelType::Text | ChannelType::Voice) {
            return Err(ChannelError::InvalidChannelType);
        }
        let channel = channel::ActiveModel {
            id: Set(Uuid::new_v4()),
            server_id: Set(Some(server_id)),
            name: Set(Some(input.name)),
            channel_type: Set(input.channel_type),
            position: Set(input.position),
            created_at: Set(Utc::now().fixed_offset()),
            ..Default::default()
        };
        Ok(channel_dto(
            self.repository.create_server_channel(channel).await?,
        ))
    }

    pub async fn update_server_channel(
        &self,
        user_id: Uuid,
        server_id: Uuid,
        channel_id: Uuid,
        input: UpdateServerChannelRequest,
    ) -> Result<ChannelDTO, ChannelError> {
        self.require_server_owner(user_id, server_id).await?;
        if input.name.is_none() && input.position.is_none() {
            return Err(ChannelError::EmptyUpdate);
        }
        let channel = self
            .repository
            .find_channel(channel_id)
            .await?
            .filter(|channel| channel.server_id == Some(server_id))
            .ok_or(ChannelError::NotFound)?;
        let mut active: channel::ActiveModel = channel.into();
        if let Some(name) = input.name {
            active.name = Set(Some(name));
        }
        if let Some(position) = input.position {
            active.position = Set(position);
        }
        Ok(channel_dto(self.repository.update_channel(active).await?))
    }

    pub async fn delete_server_channel(
        &self,
        user_id: Uuid,
        server_id: Uuid,
        channel_id: Uuid,
    ) -> Result<(), ChannelError> {
        self.require_server_owner(user_id, server_id).await?;
        let channel = self
            .repository
            .find_channel(channel_id)
            .await?
            .filter(|channel| channel.server_id == Some(server_id))
            .ok_or(ChannelError::NotFound)?;
        self.repository.delete_channel(channel.id).await?;
        Ok(())
    }

    pub async fn create_direct_message(
        &self,
        user_id: Uuid,
        input: CreateDirectMessageRequest,
    ) -> Result<ChannelDTO, ChannelError> {
        if input.user_ids.is_empty() || input.user_ids.contains(&user_id) {
            return Err(ChannelError::InvalidParticipants);
        }

        let mut user_ids = input.user_ids;
        let original_len = user_ids.len();
        user_ids.sort_unstable();
        user_ids.dedup();
        if user_ids.len() != original_len {
            return Err(ChannelError::InvalidParticipants);
        }
        for participant_id in &user_ids {
            if !self.repository.user_exists(*participant_id).await? {
                return Err(ChannelError::UserNotFound);
            }
        }

        let channel_type = if user_ids.len() == 1 {
            ChannelType::DirectMessage
        } else {
            ChannelType::GroupDirectMessage
        };
        let now = Utc::now().fixed_offset();
        let channel_model = channel::ActiveModel {
            id: Set(Uuid::new_v4()),
            server_id: Set(None),
            name: Set(None),
            channel_type: Set(channel_type),
            position: Set(0),
            created_at: Set(now),
            ..Default::default()
        };
        user_ids.push(user_id);
        let participants = user_ids
            .into_iter()
            .map(|participant_id| channel_participant::ActiveModel {
                id: Set(Uuid::new_v4()),
                channel_id: Set(Uuid::nil()),
                user_id: Set(participant_id),
                ..Default::default()
            })
            .collect();
        let channel = self
            .repository
            .create_direct_message(channel_model, participants)
            .await?;

        Ok(channel_dto(channel))
    }

    pub async fn list_participants(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
    ) -> Result<Vec<ChannelParticipantDTO>, ChannelError> {
        let channel = self.require_access(user_id, channel_id).await?;
        if !is_direct_channel(&channel) {
            return Err(ChannelError::Forbidden);
        }
        Ok(self
            .repository
            .find_participants(channel_id)
            .await?
            .into_iter()
            .map(participant_dto)
            .collect())
    }

    pub async fn add_participant(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
        input: AddChannelParticipantRequest,
    ) -> Result<ChannelParticipantDTO, ChannelError> {
        let channel = self.require_access(user_id, channel_id).await?;
        if !is_direct_channel(&channel) {
            return Err(ChannelError::Forbidden);
        }
        if !self.repository.user_exists(input.user_id).await? {
            return Err(ChannelError::UserNotFound);
        }
        if self
            .repository
            .is_user_participant(channel_id, input.user_id)
            .await?
        {
            return Err(ChannelError::AlreadyParticipant);
        }

        let mut channel_model: channel::ActiveModel = channel.clone().into();
        channel_model.channel_type = Set(if channel.channel_type == ChannelType::DirectMessage {
            ChannelType::GroupDirectMessage
        } else {
            channel.channel_type
        });
        let participant = channel_participant::ActiveModel {
            id: Set(Uuid::new_v4()),
            channel_id: Set(channel_id),
            user_id: Set(input.user_id),
            ..Default::default()
        };
        let participant = self
            .repository
            .add_participant_to_group(channel_model, participant)
            .await
            .map_err(map_add_participant_error)?;
        Ok(participant_dto(participant))
    }

    pub async fn leave_channel(&self, user_id: Uuid, channel_id: Uuid) -> Result<(), ChannelError> {
        let channel = self.require_access(user_id, channel_id).await?;
        if !is_direct_channel(&channel) {
            return Err(ChannelError::Forbidden);
        }
        let participant = self
            .repository
            .find_user_participant(channel_id, user_id)
            .await?
            .ok_or(ChannelError::Forbidden)?;
        self.repository.remove_participant(participant.id).await?;
        Ok(())
    }

    pub async fn list_messages(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
    ) -> Result<Vec<ChannelMessageDTO>, ChannelError> {
        self.require_access(user_id, channel_id).await?;
        Ok(self
            .repository
            .find_messages(channel_id)
            .await?
            .into_iter()
            .map(message_dto)
            .collect())
    }

    pub async fn get_message(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
        message_id: Uuid,
    ) -> Result<ChannelMessageDTO, ChannelError> {
        self.require_access(user_id, channel_id).await?;
        let message = self
            .repository
            .find_message(channel_id, message_id)
            .await?
            .ok_or(ChannelError::NotFound)?;
        Ok(message_dto(message))
    }

    pub async fn create_message(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
        input: CreateChannelMessageRequest,
    ) -> Result<ChannelMessageDTO, ChannelError> {
        self.require_access(user_id, channel_id).await?;
        let now = Utc::now().fixed_offset();
        let message = message::ActiveModel {
            id: Set(Uuid::new_v4()),
            author_id: Set(user_id),
            content: Set(input.content),
            created_at: Set(now),
            edited_at: Set(now),
            channel_id: Set(channel_id),
            ..Default::default()
        };
        let message = self.repository.create_message(message).await?;
        Ok(message_dto(message))
    }

    pub async fn update_message(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
        message_id: Uuid,
        input: UpdateChannelMessageRequest,
    ) -> Result<ChannelMessageDTO, ChannelError> {
        self.require_access(user_id, channel_id).await?;
        let message = self
            .repository
            .find_message(channel_id, message_id)
            .await?
            .ok_or(ChannelError::NotFound)?;
        if message.author_id != user_id {
            return Err(ChannelError::Forbidden);
        }

        let mut active: message::ActiveModel = message.into();
        active.content = Set(input.content);
        active.edited_at = Set(Utc::now().fixed_offset());
        Ok(message_dto(self.repository.update_message(active).await?))
    }

    pub async fn delete_message(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
        message_id: Uuid,
    ) -> Result<(), ChannelError> {
        let channel = self.require_access(user_id, channel_id).await?;
        let message = self
            .repository
            .find_message(channel_id, message_id)
            .await?
            .ok_or(ChannelError::NotFound)?;
        let is_server_owner = match channel.server_id {
            Some(server_id) => self.repository.is_server_owner(server_id, user_id).await?,
            None => false,
        };
        if message.author_id != user_id && !is_server_owner {
            return Err(ChannelError::Forbidden);
        }
        self.repository.delete_message(message_id).await?;
        Ok(())
    }

    async fn require_access(
        &self,
        user_id: Uuid,
        channel_id: Uuid,
    ) -> Result<channel::Model, ChannelError> {
        let channel = self
            .repository
            .find_channel(channel_id)
            .await?
            .ok_or(ChannelError::NotFound)?;
        let has_access = match channel.server_id {
            Some(server_id) => self.repository.is_server_member(server_id, user_id).await?,
            None => {
                self.repository
                    .is_user_participant(channel_id, user_id)
                    .await?
            }
        };
        if !has_access {
            return Err(ChannelError::Forbidden);
        }
        Ok(channel)
    }

    async fn require_server_member(
        &self,
        user_id: Uuid,
        server_id: Uuid,
    ) -> Result<(), ChannelError> {
        if self
            .repository
            .find_server_owner_id(server_id)
            .await?
            .is_none()
        {
            return Err(ChannelError::ServerNotFound);
        }
        if !self.repository.is_server_member(server_id, user_id).await? {
            return Err(ChannelError::Forbidden);
        }
        Ok(())
    }

    async fn require_server_owner(
        &self,
        user_id: Uuid,
        server_id: Uuid,
    ) -> Result<(), ChannelError> {
        let owner_id = self
            .repository
            .find_server_owner_id(server_id)
            .await?
            .ok_or(ChannelError::ServerNotFound)?;
        if owner_id != user_id {
            return Err(ChannelError::Forbidden);
        }
        Ok(())
    }
}

fn channel_dto(channel: channel::Model) -> ChannelDTO {
    ChannelDTO {
        id: channel.id,
        server_id: channel.server_id,
        name: channel.name,
        channel_type: channel.channel_type,
        position: channel.position,
        created_at: channel.created_at,
    }
}

fn participant_dto(participant: channel_participant::Model) -> ChannelParticipantDTO {
    ChannelParticipantDTO {
        id: participant.id,
        channel_id: participant.channel_id,
        user_id: participant.user_id,
    }
}

fn message_dto(message: message::Model) -> ChannelMessageDTO {
    ChannelMessageDTO {
        id: message.id,
        author_id: message.author_id,
        content: message.content,
        channel_id: message.channel_id,
        created_at: message.created_at,
        edited_at: message.edited_at,
    }
}

fn is_direct_channel(channel: &channel::Model) -> bool {
    channel.server_id.is_none()
        && matches!(
            channel.channel_type,
            ChannelType::DirectMessage | ChannelType::GroupDirectMessage
        )
}

fn map_add_participant_error(err: DbErr) -> ChannelError {
    let constraint = match &err {
        DbErr::Exec(RuntimeErr::SqlxError(sqlx_err))
        | DbErr::Query(RuntimeErr::SqlxError(sqlx_err)) => match sqlx_err.as_ref() {
            sea_orm::sqlx::Error::Database(db_err) => db_err.constraint(),
            _ => None,
        },
        _ => None,
    };

    match constraint {
        Some("idx-channel-participants-channel-user") => ChannelError::AlreadyParticipant,
        _ => ChannelError::Database(err),
    }
}
