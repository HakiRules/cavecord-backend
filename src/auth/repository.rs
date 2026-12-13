use sea_orm::{DatabaseConnection, DbErr, EntityTrait};

use crate::entities::session;

#[derive(Clone)]
pub struct SessionRepository {
    db: DatabaseConnection,
}

impl SessionRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        session_model: session::ActiveModel,
    ) -> Result<session::Model, sea_orm::DbErr> {
        session::Entity::insert(session_model)
            .exec_with_returning(&self.db)
            .await
    }

    pub async fn find_by_token_hash(
        &self,
        token_hash: String,
    ) -> Result<Vec<session::Model>, DbErr> {
        session::Entity::find_by_token_hash(token_hash)
            .all(&self.db)
            .await
    }
}
