use serde::Deserialize;
use validator::Validate;

use crate::common::patch::Patch;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateItemRequest {
    #[validate(length(min = 1, max = 100, message = "道具名称长度需在 1-100 之间"))]
    pub name: String,
    pub category: Option<String>,
    pub rarity: Option<String>,
    pub description: Option<String>,
    pub origin: Option<String>,
    pub ability: Option<String>,
    pub usage_rule: Option<String>,
    pub side_effect: Option<String>,
    pub current_owner_character_id: Option<i32>,
    pub current_owner_force_id: Option<i32>,
    pub current_location_id: Option<i32>,
    pub status: Option<String>,
    #[validate(range(min = 0, message = "剩余冷却不能为负数"))]
    pub cooldown_remaining: Option<i32>,
    #[validate(range(min = 0, message = "最大冷却不能为负数"))]
    pub max_cooldown: Option<i32>,
    #[validate(range(min = 0, message = "耐久度不能为负数"))]
    pub durability: Option<i32>,
    #[validate(range(min = 0, message = "最大耐久度不能为负数"))]
    pub max_durability: Option<i32>,
    pub level: Option<String>,
    pub is_plot_item: Option<bool>,
    pub first_appearance_chapter_id: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateItemRequest {
    #[validate(length(min = 1, max = 100, message = "道具名称长度需在 1-100 之间"))]
    pub name: Option<String>,
    #[serde(default)]
    pub category: Patch<String>,
    #[serde(default)]
    pub rarity: Patch<String>,
    #[serde(default)]
    pub description: Patch<String>,
    #[serde(default)]
    pub origin: Patch<String>,
    #[serde(default)]
    pub ability: Patch<String>,
    #[serde(default)]
    pub usage_rule: Patch<String>,
    #[serde(default)]
    pub side_effect: Patch<String>,
    #[serde(default)]
    pub current_owner_character_id: Patch<i32>,
    #[serde(default)]
    pub current_owner_force_id: Patch<i32>,
    #[serde(default)]
    pub current_location_id: Patch<i32>,
    pub status: Option<String>,
    #[validate(range(min = 0, message = "剩余冷却不能为负数"))]
    pub cooldown_remaining: Option<i32>,
    #[validate(range(min = 0, message = "最大冷却不能为负数"))]
    pub max_cooldown: Option<i32>,
    #[validate(range(min = 0, message = "耐久度不能为负数"))]
    pub durability: Option<i32>,
    #[validate(range(min = 0, message = "最大耐久度不能为负数"))]
    pub max_durability: Option<i32>,
    #[serde(default)]
    pub level: Patch<String>,
    pub is_plot_item: Option<bool>,
    #[serde(default)]
    pub first_appearance_chapter_id: Patch<i32>,
    #[serde(default)]
    pub notes: Patch<String>,
    pub state_change_chapter_id: Option<i32>,
}
