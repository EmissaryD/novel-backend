use crate::{
    common::error::{AppError, AppResult},
    features::system::{SettingResponse, SharedSystemSettingRepository},
};

#[derive(Clone)]
pub struct SystemService {
    setting_repository: SharedSystemSettingRepository,
}

impl SystemService {
    pub fn new(setting_repository: SharedSystemSettingRepository) -> Self {
        Self { setting_repository }
    }

    pub async fn get_setting(&self, key: &str) -> AppResult<SettingResponse> {
        let setting = self
            .setting_repository
            .get(key)
            .await?
            .ok_or_else(|| AppError::not_found("设置项不存在"))?;
        Ok(setting.into())
    }

    pub async fn set_setting(&self, key: &str, value: &str) -> AppResult<SettingResponse> {
        let setting = self.setting_repository.set(key, value).await?;
        Ok(setting.into())
    }
}
