use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromRow)]
pub struct Location {
    pub id: i32,
    pub novel_id: i32,
    pub name: String,
    pub parent_location_id: Option<i32>,
    pub description: Option<String>,
    pub faction_id: Option<i32>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocationDto {
    pub id: i32,
    pub novel_id: i32,
    pub name: String,
    pub parent_location_id: Option<i32>,
    pub description: Option<String>,
    pub faction_id: Option<i32>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<Location> for LocationDto {
    fn from(l: Location) -> Self {
        Self {
            id: l.id,
            novel_id: l.novel_id,
            name: l.name,
            parent_location_id: l.parent_location_id,
            description: l.description,
            faction_id: l.faction_id,
            created_at: l.created_at,
            updated_at: l.updated_at,
        }
    }
}
