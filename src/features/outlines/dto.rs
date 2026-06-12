use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOutlineRequest {
    #[validate(range(min = 1, message = "章节序号必须大于 0"))]
    pub chapter_index: i32,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub goal: Option<String>,
    pub conflict: Option<String>,
    pub turning_point: Option<String>,
    pub result: Option<String>,
    pub foreshadowing: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateOutlineRequest {
    #[validate(range(min = 1, message = "章节序号必须大于 0"))]
    pub chapter_index: Option<i32>,
    #[serde(default)]
    pub title: Patch<String>,
    #[serde(default)]
    pub summary: Patch<String>,
    #[serde(default)]
    pub goal: Patch<String>,
    #[serde(default)]
    pub conflict: Patch<String>,
    #[serde(default)]
    pub turning_point: Patch<String>,
    #[serde(default)]
    pub result: Patch<String>,
    #[serde(default)]
    pub foreshadowing: Patch<String>,
}
