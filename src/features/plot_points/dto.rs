use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreatePlotPointRequest {
    #[validate(length(min = 1, max = 200, message = "剧情点标题长度需在 1-200 之间"))]
    pub title: String,
    pub chapter_id: Option<i32>,
    pub outline_id: Option<i32>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub content: Option<String>,
    pub status: Option<String>,
    pub related_character_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePlotPointRequest {
    #[validate(length(min = 1, max = 200, message = "剧情点标题长度需在 1-200 之间"))]
    pub title: Option<String>,
    #[serde(default)]
    pub chapter_id: Patch<i32>,
    #[serde(default)]
    pub outline_id: Patch<i32>,
    #[serde(rename = "type")]
    #[serde(default)]
    pub r#type: Patch<String>,
    #[serde(default)]
    pub content: Patch<String>,
    pub status: Option<String>,
    #[serde(default)]
    pub related_character_id: Patch<i32>,
}
