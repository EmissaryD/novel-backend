use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateChapterRequest {
    #[validate(range(min = 1, message = "章节序号必须大于 0"))]
    pub chapter_index: i32,
    pub outline_id: Option<i32>,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub main_text: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateChapterRequest {
    #[validate(range(min = 1, message = "章节序号必须大于 0"))]
    pub chapter_index: Option<i32>,
    #[serde(default)]
    pub outline_id: Patch<i32>,
    #[serde(default)]
    pub title: Patch<String>,
    #[serde(default)]
    pub summary: Patch<String>,
    #[serde(default)]
    pub main_text: Patch<String>,
    pub status: Option<String>,
}
