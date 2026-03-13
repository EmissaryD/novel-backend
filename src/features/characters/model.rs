use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct Character {
    pub id: i32,
    pub novel_id: i32,
    pub name: String,
    pub gender: Option<String>,
    pub age: Option<i32>,
    pub identity: Option<String>,
    pub nickname: Option<String>,
    pub personality: Option<String>,
    pub appearance: Option<String>,
    pub background: Option<String>,
    pub goal: Option<String>,
    pub secret: Option<String>,
    pub ability: Option<String>,
    pub level: Option<String>,
    pub force_id: Option<i32>,
    pub attitude_to_protagonist: Option<String>,
    pub position: Option<String>,
    pub is_protagonist: bool,
    pub is_important: bool,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct CharacterDto {
    pub id: i32,
    pub novel_id: i32,
    pub name: String,
    pub gender: Option<String>,
    pub age: Option<i32>,
    pub identity: Option<String>,
    pub nickname: Option<String>,
    pub personality: Option<String>,
    pub appearance: Option<String>,
    pub background: Option<String>,
    pub goal: Option<String>,
    pub secret: Option<String>,
    pub ability: Option<String>,
    pub level: Option<String>,
    pub force_id: Option<i32>,
    pub attitude_to_protagonist: Option<String>,
    pub position: Option<String>,
    pub is_protagonist: bool,
    pub is_important: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Character> for CharacterDto {
    fn from(c: Character) -> Self {
        Self {
            id: c.id,
            novel_id: c.novel_id,
            name: c.name,
            gender: c.gender,
            age: c.age,
            identity: c.identity,
            nickname: c.nickname,
            personality: c.personality,
            appearance: c.appearance,
            background: c.background,
            goal: c.goal,
            secret: c.secret,
            ability: c.ability,
            level: c.level,
            force_id: c.force_id,
            attitude_to_protagonist: c.attitude_to_protagonist,
            position: c.position,
            is_protagonist: c.is_protagonist,
            is_important: c.is_important,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }
    }
}

// ── Relationship ──

#[derive(Debug, Clone, FromRow)]
pub struct CharacterRelationship {
    pub id: i32,
    pub novel_id: i32,
    pub character_id: i32,
    pub related_character_id: i32,
    pub relation_type: Option<String>,
    pub description: Option<String>,
    pub intimacy: i32,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct CharacterRelationshipDto {
    pub id: i32,
    pub novel_id: i32,
    pub character_id: i32,
    pub related_character_id: i32,
    pub relation_type: Option<String>,
    pub description: Option<String>,
    pub intimacy: i32,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<CharacterRelationship> for CharacterRelationshipDto {
    fn from(r: CharacterRelationship) -> Self {
        Self {
            id: r.id,
            novel_id: r.novel_id,
            character_id: r.character_id,
            related_character_id: r.related_character_id,
            relation_type: r.relation_type,
            description: r.description,
            intimacy: r.intimacy,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
