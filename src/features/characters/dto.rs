use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateCharacterRequest {
    #[validate(length(min = 1, max = 100, message = "角色名长度需在 1-100 之间"))]
    pub name: String,
    pub gender: Option<String>,
    pub age: Option<i32>,
    pub identity: Option<String>,
    pub nickname: Option<String>,
    pub personality: Option<String>,
    pub appearance: Option<String>,
    pub background: Option<String>,
    pub goal: Option<String>,
    pub secret: Option<String>,
    pub ability: Option<String>,
    pub level: Option<String>,
    pub force_id: Option<i32>,
    pub attitude_to_protagonist: Option<String>,
    pub position: Option<String>,
    pub is_protagonist: Option<bool>,
    pub is_important: Option<bool>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateCharacterRequest {
    #[validate(length(min = 1, max = 100, message = "角色名长度需在 1-100 之间"))]
    pub name: Option<String>,
    #[serde(default)]
    pub gender: Patch<String>,
    #[serde(default)]
    pub age: Patch<i32>,
    #[serde(default)]
    pub identity: Patch<String>,
    #[serde(default)]
    pub nickname: Patch<String>,
    #[serde(default)]
    pub personality: Patch<String>,
    #[serde(default)]
    pub appearance: Patch<String>,
    #[serde(default)]
    pub background: Patch<String>,
    #[serde(default)]
    pub goal: Patch<String>,
    #[serde(default)]
    pub secret: Patch<String>,
    #[serde(default)]
    pub ability: Patch<String>,
    #[serde(default)]
    pub level: Patch<String>,
    #[serde(default)]
    pub force_id: Patch<i32>,
    #[serde(default)]
    pub attitude_to_protagonist: Patch<String>,
    #[serde(default)]
    pub position: Patch<String>,
    pub is_protagonist: Option<bool>,
    pub is_important: Option<bool>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateRelationshipRequest {
    pub related_character_id: i32,
    pub relation_type: Option<String>,
    pub description: Option<String>,
    pub intimacy: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateRelationshipRequest {
    pub relation_type: Option<String>,
    pub description: Option<String>,
    pub intimacy: Option<i32>,
}
