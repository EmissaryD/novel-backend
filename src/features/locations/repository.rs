use sqlx::PgPool;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
};

use super::model::Location;

#[derive(Debug, Clone)]
pub struct LocationRepository {
    db: PgPool,
}

impl LocationRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        name: &str,
        parent_location_id: Option<i32>,
        description: Option<&str>,
        faction_id: Option<i32>,
    ) -> AppResult<Location> {
        sqlx::query_as::<_, Location>(
            r#"INSERT INTO locations (novel_id, name, parent_location_id, description, faction_id)
               VALUES ($1, $2, $3, $4, $5)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(name)
        .bind(parent_location_id)
        .bind(description)
        .bind(faction_id)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Location>> {
        sqlx::query_as::<_, Location>("SELECT * FROM locations WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn list_by_novel_paginated(
        &self,
        novel_id: i32,
        limit: u32,
        offset: u32,
    ) -> AppResult<Vec<Location>> {
        sqlx::query_as::<_, Location>(
            "SELECT * FROM locations WHERE novel_id = $1 ORDER BY name LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM locations WHERE novel_id = $1")
            .bind(novel_id)
            .fetch_one(&self.db)
            .await?;
        Ok(count.0 as u32)
    }

    pub async fn location_belongs_to_novel(
        &self,
        location_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Locations, location_id, novel_id).await
    }

    pub async fn force_belongs_to_novel(&self, force_id: i32, novel_id: i32) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Forces, force_id, novel_id).await
    }

    pub async fn update(
        &self,
        id: i32,
        name: Option<&str>,
        parent_location_id: Option<i32>,
        description: Option<&str>,
        faction_id: Option<i32>,
    ) -> AppResult<Location> {
        sqlx::query_as::<_, Location>(
            r#"UPDATE locations SET
                name = COALESCE($2, name),
                parent_location_id = COALESCE($3, parent_location_id),
                description = COALESCE($4, description),
                faction_id = COALESCE($5, faction_id)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(parent_location_id)
        .bind(description)
        .bind(faction_id)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM locations WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
