use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateNovelRequest {
    #[validate(length(min = 1, max = 200, message = "书名长度需在 1-200 之间"))]
    pub name: String,
    pub description: Option<String>,
    pub genre: Option<String>,
    pub topic: Option<String>,
    pub worldview: Option<String>,
    pub outline: Option<String>,
    pub total_chapters: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateNovelRequest {
    #[validate(length(min = 1, max = 200, message = "书名长度需在 1-200 之间"))]
    pub name: Option<String>,
    pub description: Option<String>,
    pub genre: Option<String>,
    pub topic: Option<String>,
    pub worldview: Option<String>,
    pub outline: Option<String>,
    pub protagonist_id: Option<i32>,
    pub status: Option<String>,
    pub total_chapters: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertWritingConfigRequest {
    pub language: Option<String>,
    pub style: Option<String>,
    pub tense: Option<String>,
    pub perspective: Option<String>,
    pub target_words_per_chapter: Option<i32>,
    pub model_name: Option<String>,
    pub temperature: Option<rust_decimal::Decimal>,
    pub extra_prompt: Option<String>,
}
