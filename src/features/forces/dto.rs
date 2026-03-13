use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateForceRequest {
    #[validate(length(min = 1, max = 100, message = "势力名称长度需在 1-100 之间"))]
    pub name: String,
    pub description: Option<String>,
    pub ideology: Option<String>,
    pub attitude: Option<String>,
    pub position: Option<String>,
    pub leader_character_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateForceRequest {
    #[validate(length(min = 1, max = 100, message = "势力名称长度需在 1-100 之间"))]
    pub name: Option<String>,
    pub description: Option<String>,
    pub ideology: Option<String>,
    pub attitude: Option<String>,
    pub position: Option<String>,
    pub leader_character_id: Option<i32>,
}
