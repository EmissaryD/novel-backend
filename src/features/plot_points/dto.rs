use serde::Deserialize;
use validator::Validate;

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
    pub chapter_id: Option<i32>,
    pub outline_id: Option<i32>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub content: Option<String>,
    pub status: Option<String>,
    pub related_character_id: Option<i32>,
}
