use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOutlineRequest {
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
    pub chapter_index: Option<i32>,
    pub title: Option<String>,
    pub summary: Option<String>,
    pub goal: Option<String>,
    pub conflict: Option<String>,
    pub turning_point: Option<String>,
    pub result: Option<String>,
    pub foreshadowing: Option<String>,
}
