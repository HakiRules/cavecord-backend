use sea_orm::{DatabaseConnection, EntityTrait, prelude::Uuid};

use crate::entities::user;

#[derive(Clone)]
pub struct UserRepository {
    db: DatabaseConnection,
}

impl UserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn find_all(&self) -> Result<Vec<user::Model>, sea_orm::DbErr> {
        user::Entity::find().all(&self.db).await
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<user::Model>, sea_orm::DbErr> {
        user::Entity::find_by_id(id).one(&self.db).await
    }
    pub async fn find_by_username(
        &self,
        username: String,
    ) -> Result<Option<user::Model>, sea_orm::DbErr> {
        user::Entity::find_by_username(username).one(&self.db).await
    }

    pub async fn create(
        &self,
        user_model: user::ActiveModel,
    ) -> Result<user::Model, sea_orm::DbErr> {
        user::Entity::insert(user_model)
            .exec_with_returning(&self.db)
            .await
    }
}
