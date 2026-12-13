use chrono::Utc;
use sea_orm::{ActiveValue::Set, DbErr, RuntimeErr, prelude::Uuid};

use crate::{
    entities::{message, server, server_member},
    servers::{
        dto::{
            AddServerMemberRequest, CreateMessageRequest, CreateServerRequest, MessageDTO,
            ServerDTO, ServerMemberDTO,
        },
        errors::ServerError,
        repository::ServerRepository,
    },
};

#[derive(Clone)]
pub struct ServerService {
    repository: ServerRepository,
}

impl ServerService {
    pub fn new(repository: ServerRepository) -> Self {
        Self { repository }
    }

    pub async fn create_server(
        &self,
        owner_id: Uuid,
        input: CreateServerRequest,
    ) -> Result<ServerDTO, ServerError> {
        let now = Utc::now().fixed_offset();
        let server_model = server::ActiveModel {
            id: Set(Uuid::new_v4()),
            name: Set(input.name),
            owner_id: Set(owner_id),
            icon_url: Set(input.icon_url),
            created_at: Set(now),
            ..Default::default()
        };
        let server = self
            .repository
            .create_server_with_owner(server_model, owner_id, now)
            .await?;

        Ok(ServerDTO {
            id: server.id,
            name: server.name,
            owner_id: server.owner_id,
            icon_url: server.icon_url,
            created_at: server.created_at,
        })
    }

    pub async fn add_member(
        &self,
        actor_id: Uuid,
        server_id: Uuid,
        input: AddServerMemberRequest,
    ) -> Result<ServerMemberDTO, ServerError> {
        let owner_id = self
            .repository
            .find_owner_id(server_id)
            .await?
            .ok_or(ServerError::ServerNotFound)?;
        if owner_id != actor_id {
            return Err(ServerError::Forbidden);
        }
        if !self.repository.user_exists(input.user_id).await? {
            return Err(ServerError::UserNotFound);
        }
        if self.repository.is_member(server_id, input.user_id).await? {
            return Err(ServerError::AlreadyMember);
        }

        let member = server_member::ActiveModel {
            id: Set(Uuid::new_v4()),
            server_id: Set(server_id),
            user_id: Set(input.user_id),
            joined_at: Set(Utc::now().fixed_offset()),
            ..Default::default()
        };
        let member = self
            .repository
            .add_member(member)
            .await
            .map_err(map_add_member_error)?;

        Ok(ServerMemberDTO {
            id: member.id,
            server_id: member.server_id,
            user_id: member.user_id,
            joined_at: member.joined_at,
        })
    }

    pub async fn create_message(
        &self,
        author_id: Uuid,
        server_id: Uuid,
        channel_id: Uuid,
        input: CreateMessageRequest,
    ) -> Result<MessageDTO, ServerError> {
        if self.repository.find_owner_id(server_id).await?.is_none() {
            return Err(ServerError::ServerNotFound);
        }
        if !self.repository.is_member(server_id, author_id).await? {
            return Err(ServerError::Forbidden);
        }
        if !self
            .repository
            .channel_belongs_to_server(server_id, channel_id)
            .await?
        {
            return Err(ServerError::ChannelNotFound);
        }

        let now = Utc::now().fixed_offset();
        let message = message::ActiveModel {
            id: Set(Uuid::new_v4()),
            author_id: Set(author_id),
            content: Set(input.content),
            created_at: Set(now),
            edited_at: Set(now),
            channel_id: Set(channel_id),
            ..Default::default()
        };
        let message = self.repository.create_message(message).await?;

        Ok(MessageDTO {
            id: message.id,
            author_id: message.author_id,
            content: message.content,
            channel_id: message.channel_id,
            created_at: message.created_at,
            edited_at: message.edited_at,
        })
    }
}

fn map_add_member_error(err: DbErr) -> ServerError {
    let constraint = match &err {
        DbErr::Exec(RuntimeErr::SqlxError(sqlx_err))
        | DbErr::Query(RuntimeErr::SqlxError(sqlx_err)) => match sqlx_err.as_ref() {
            sea_orm::sqlx::Error::Database(db_err) => db_err.constraint(),
            _ => None,
        },
        _ => None,
    };

    match constraint {
        Some("idx-server-members-server-user") => ServerError::AlreadyMember,
        _ => ServerError::Database(err),
    }
}
