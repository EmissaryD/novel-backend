use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateForeshadowingRequest {
    #[validate(length(min = 1, max = 200, message = "伏笔标题长度需在 1-200 之间"))]
    pub title: String,
    #[validate(length(min = 1, message = "伏笔内容不能为空"))]
    pub content: String,
    pub category: Option<String>,
    pub importance: Option<String>,
    pub source_outline_id: Option<i32>,
    pub source_chapter_id: Option<i32>,
    pub source_text_excerpt: Option<String>,
    pub expected_payoff: Option<String>,
    pub payoff_outline_id: Option<i32>,
    pub payoff_chapter_id: Option<i32>,
    pub actual_payoff_text: Option<String>,
    pub status: Option<String>,
    pub related_character_id: Option<i32>,
    pub related_item_id: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateForeshadowingRequest {
    #[validate(length(min = 1, max = 200, message = "伏笔标题长度需在 1-200 之间"))]
    pub title: Option<String>,
    pub content: Option<String>,
    #[serde(default)]
    pub category: Patch<String>,
    pub importance: Option<String>,
    #[serde(default)]
    pub source_outline_id: Patch<i32>,
    #[serde(default)]
    pub source_chapter_id: Patch<i32>,
    #[serde(default)]
    pub source_text_excerpt: Patch<String>,
    #[serde(default)]
    pub expected_payoff: Patch<String>,
    #[serde(default)]
    pub payoff_outline_id: Patch<i32>,
    #[serde(default)]
    pub payoff_chapter_id: Patch<i32>,
    #[serde(default)]
    pub actual_payoff_text: Patch<String>,
    pub status: Option<String>,
    #[serde(default)]
    pub related_character_id: Patch<i32>,
    #[serde(default)]
    pub related_item_id: Patch<i32>,
    #[serde(default)]
    pub notes: Patch<String>,
}
