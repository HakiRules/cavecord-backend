use chrono::{Duration, Utc};
use sea_orm::{ActiveValue::Set, prelude::Uuid};

use crate::{
    auth::{
        dto::{CreateSessionInput, SessionDTO},
        errors::SessionError,
        repository::SessionRepository,
    },
    entities::session,
};

#[derive(Clone)]
pub struct SessionService {
    repository: SessionRepository,
}

impl SessionService {
    pub fn new(repository: SessionRepository) -> Self {
        Self { repository }
    }

    pub async fn create_session(
        &self,
        session_input: CreateSessionInput,
    ) -> Result<SessionDTO, SessionError> {
        let expires_at = Utc::now() + Duration::days(7);
        let session_model = session::ActiveModel {
            id: Set(Uuid::new_v4()),
            token_hash: Set(session_input.token_hash),
            user_id: Set(session_input.user_id),
            created_at: Set(Utc::now().fixed_offset()),
            expires_at: Set(expires_at.fixed_offset()),
            ..Default::default()
        };
        let session = self.repository.create(session_model).await?;
        Ok(SessionDTO {
            user_id: session.user_id.to_string(),
            token_hash: session.token_hash,
            expires_at: session.expires_at,
        })
    }
}
