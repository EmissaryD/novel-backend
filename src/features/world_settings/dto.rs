use serde::Deserialize;
use validator::Validate;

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
    pub category: Option<String>,
    pub content: Option<String>,
}
