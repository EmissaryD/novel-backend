use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateToolRequest {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(min = 1, max = 500))]
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateToolRequest {
    #[validate(length(min = 1, max = 500))]
    pub description: Option<String>,
    pub parameters: Option<serde_json::Value>,
    pub is_enabled: Option<bool>,
}
