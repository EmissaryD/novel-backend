use serde::Deserialize;
use validator::Validate;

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
    pub cooldown_remaining: Option<i32>,
    pub max_cooldown: Option<i32>,
    pub durability: Option<i32>,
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
    pub cooldown_remaining: Option<i32>,
    pub max_cooldown: Option<i32>,
    pub durability: Option<i32>,
    pub max_durability: Option<i32>,
    pub level: Option<String>,
    pub is_plot_item: Option<bool>,
    pub first_appearance_chapter_id: Option<i32>,
    pub notes: Option<String>,
}
