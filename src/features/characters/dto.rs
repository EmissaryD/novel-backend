use serde::Deserialize;
use validator::Validate;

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
