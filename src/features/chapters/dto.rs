use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateChapterRequest {
    pub chapter_index: i32,
    pub outline_id: Option<i32>,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub main_text: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateChapterRequest {
    pub chapter_index: Option<i32>,
    pub outline_id: Option<i32>,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub main_text: Option<String>,
    pub status: Option<String>,
}
