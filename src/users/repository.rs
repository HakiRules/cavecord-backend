use sea_orm::{DatabaseConnection, EntityTrait};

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
}
