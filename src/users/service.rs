use crate::users::{dto::UserDTO, errors::UserError, repository::UserRepository};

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
                id: user.id.to_string(),
                username: user.username,
            })
            .collect())
    }
}
