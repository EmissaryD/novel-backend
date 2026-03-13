use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct Item {
    pub id: i32,
    pub novel_id: i32,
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
    pub status: String,
    pub cooldown_remaining: i32,
    pub max_cooldown: i32,
    pub durability: i32,
    pub max_durability: i32,
    pub level: Option<String>,
    pub is_plot_item: bool,
    pub first_appearance_chapter_id: Option<i32>,
    pub notes: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemDto {
    pub id: i32,
    pub novel_id: i32,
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
    pub status: String,
    pub cooldown_remaining: i32,
    pub max_cooldown: i32,
    pub durability: i32,
    pub max_durability: i32,
    pub level: Option<String>,
    pub is_plot_item: bool,
    pub first_appearance_chapter_id: Option<i32>,
    pub notes: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Item> for ItemDto {
    fn from(i: Item) -> Self {
        Self {
            id: i.id,
            novel_id: i.novel_id,
            name: i.name,
            category: i.category,
            rarity: i.rarity,
            description: i.description,
            origin: i.origin,
            ability: i.ability,
            usage_rule: i.usage_rule,
            side_effect: i.side_effect,
            current_owner_character_id: i.current_owner_character_id,
            current_owner_force_id: i.current_owner_force_id,
            current_location_id: i.current_location_id,
            status: i.status,
            cooldown_remaining: i.cooldown_remaining,
            max_cooldown: i.max_cooldown,
            durability: i.durability,
            max_durability: i.max_durability,
            level: i.level,
            is_plot_item: i.is_plot_item,
            first_appearance_chapter_id: i.first_appearance_chapter_id,
            notes: i.notes,
            created_at: i.created_at,
            updated_at: i.updated_at,
        }
    }
}
