use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateLocationRequest {
    #[validate(length(min = 1, max = 100, message = "地点名称长度需在 1-100 之间"))]
    pub name: String,
    pub parent_location_id: Option<i32>,
    pub description: Option<String>,
    pub faction_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateLocationRequest {
    #[validate(length(min = 1, max = 100, message = "地点名称长度需在 1-100 之间"))]
    pub name: Option<String>,
    #[serde(default)]
    pub parent_location_id: Patch<i32>,
    #[serde(default)]
    pub description: Patch<String>,
    #[serde(default)]
    pub faction_id: Patch<i32>,
}
