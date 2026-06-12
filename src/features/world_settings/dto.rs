use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateWorldSettingRequest {
    #[validate(length(min = 1, max = 100, message = "设定名称长度需在 1-100 之间"))]
    pub name: String,
    pub category: Option<String>,
    pub content: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateWorldSettingRequest {
    #[validate(length(min = 1, max = 100, message = "设定名称长度需在 1-100 之间"))]
    pub name: Option<String>,
    #[serde(default)]
    pub category: Patch<String>,
    #[serde(default)]
    pub content: Patch<String>,
}
