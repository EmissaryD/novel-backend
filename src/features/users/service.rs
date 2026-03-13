use uuid::Uuid;

use crate::{
    common::error::{AppError, AppResult},
    features::users::{SharedUserRepository, UserProfile},
};

#[derive(Clone)]
pub struct UserService {
    user_repository: SharedUserRepository,
}

impl UserService {
    pub fn new(user_repository: SharedUserRepository) -> Self {
        Self { user_repository }
    }

    pub async fn get_profile(&self, user_id: Uuid) -> AppResult<UserProfile> {
        let user = self
            .user_repository
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("用户不存在"))?;

        Ok(user.into())
    }
}
