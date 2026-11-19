use chrono::Utc;
use sea_orm::{ActiveValue::Set, prelude::Uuid};

use crate::{
    entities::user,
    users::{
        dto::{CreateUserInput, UserDTO},
        errors::UserError,
        repository::UserRepository,
    },
};

#[derive(Clone)]
pub struct UserService {
    repository: UserRepository,
}

impl UserService {
    pub fn new(repository: UserRepository) -> Self {
        Self { repository }
    }

    pub async fn get_users(&self) -> Result<Vec<UserDTO>, UserError> {
        let users = self.repository.find_all().await?;

        Ok(users
            .into_iter()
            .map(|user| UserDTO {
                id: user.id,
                username: user.username,
            })
            .collect())
    }

    pub async fn get_user(&self, id: Uuid) -> Result<Option<UserDTO>, UserError> {
        let user = self.repository.find_by_id(id).await?;
        Ok(user.map(|model| UserDTO {
            id: model.id,
            username: model.username,
        }))
    }

    pub async fn get_user_by_username(
        &self,
        username: String,
    ) -> Result<Option<UserDTO>, UserError> {
        let user = self.repository.find_by_username(username).await?;
        Ok(user.map(|model| UserDTO {
            id: model.id,
            username: model.username,
        }))
    }

    pub async fn create_user(&self, user_input: CreateUserInput) -> Result<UserDTO, UserError> {
        let user_model = user::ActiveModel {
            id: Set(Uuid::new_v4()),
            username: Set(user_input.username),
            email: Set(user_input.email),
            password_hash: Set(user_input.password_hash),
            created_at: Set(Utc::now().fixed_offset()),
            ..Default::default()
        };

        let user = self.repository.create(user_model).await?;
        Ok(UserDTO {
            id: user.id,
            username: user.username,
        })
    }
}
