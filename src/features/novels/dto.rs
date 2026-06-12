use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateNovelRequest {
    #[validate(length(min = 1, max = 200, message = "书名长度需在 1-200 之间"))]
    pub name: String,
    pub description: Option<String>,
    pub genre: Option<String>,
    pub topic: Option<String>,
    pub worldview: Option<String>,
    pub outline: Option<String>,
    #[validate(range(min = 0, message = "总章节数不能为负数"))]
    pub total_chapters: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateNovelRequest {
    #[validate(length(min = 1, max = 200, message = "书名长度需在 1-200 之间"))]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Patch<String>,
    #[serde(default)]
    pub genre: Patch<String>,
    #[serde(default)]
    pub topic: Patch<String>,
    #[serde(default)]
    pub worldview: Patch<String>,
    #[serde(default)]
    pub outline: Patch<String>,
    #[serde(default)]
    pub protagonist_id: Patch<i32>,
    pub status: Option<String>,
    #[validate(range(min = 0, message = "总章节数不能为负数"))]
    pub total_chapters: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertWritingConfigRequest {
    pub language: Option<String>,
    #[serde(default)]
    pub style: Patch<String>,
    #[serde(default)]
    pub tense: Patch<String>,
    #[serde(default)]
    pub perspective: Patch<String>,
    #[validate(range(min = 1, message = "目标字数必须大于 0"))]
    pub target_words_per_chapter: Option<i32>,
    #[serde(default)]
    pub model_name: Patch<String>,
    #[serde(default)]
    pub temperature: Patch<rust_decimal::Decimal>,
    #[serde(default)]
    pub extra_prompt: Patch<String>,
}
