use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateGenerationLogRequest {
    pub chapter_id: Option<i32>,
    pub outline_id: Option<i32>,
    pub action: Option<String>,
    pub input_prompt: Option<String>,
    pub output_text: Option<String>,
    pub model_name: Option<String>,
    pub status: Option<String>,
    pub error_message: Option<String>,
}
