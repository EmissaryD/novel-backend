use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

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
    #[serde(default)]
    pub description: Patch<String>,
    #[serde(default)]
    pub ideology: Patch<String>,
    #[serde(default)]
    pub attitude: Patch<String>,
    #[serde(default)]
    pub position: Patch<String>,
    #[serde(default)]
    pub leader_character_id: Patch<i32>,
}
