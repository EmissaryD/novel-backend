use sqlx::PgPool;

use super::model::Force;
use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
    patch::Patch,
};

#[derive(Debug, Clone)]
pub struct ForceRepository {
    db: PgPool,
}

impl ForceRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        name: &str,
        description: Option<&str>,
        ideology: Option<&str>,
        attitude: Option<&str>,
        position: Option<&str>,
        leader_character_id: Option<i32>,
    ) -> AppResult<Force> {
        sqlx::query_as::<_, Force>(
            r#"INSERT INTO forces (novel_id, name, description, ideology, attitude, position, leader_character_id)
               VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING *"#,
        )
        .bind(novel_id).bind(name).bind(description).bind(ideology).bind(attitude).bind(position).bind(leader_character_id)
        .fetch_one(&self.db).await.map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Force>> {
        sqlx::query_as::<_, Force>("SELECT * FROM forces WHERE id = $1")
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
    ) -> AppResult<Vec<Force>> {
        sqlx::query_as::<_, Force>(
            "SELECT * FROM forces WHERE novel_id = $1 ORDER BY id LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM forces WHERE novel_id = $1")
            .bind(novel_id)
            .fetch_one(&self.db)
            .await?;
        Ok(count.0 as u32)
    }

    pub async fn character_belongs_to_novel(
        &self,
        character_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(
            &self.db,
            NovelScopedTable::Characters,
            character_id,
            novel_id,
        )
        .await
    }

    pub async fn update(
        &self,
        id: i32,
        name: Option<&str>,
        description: Patch<&str>,
        ideology: Patch<&str>,
        attitude: Patch<&str>,
        position: Patch<&str>,
        leader_character_id: Patch<&i32>,
    ) -> AppResult<Force> {
        sqlx::query_as::<_, Force>(
            r#"UPDATE forces SET
                name = COALESCE($2, name),
                description = CASE WHEN $3 THEN NULL WHEN $4 IS NULL THEN description ELSE $4 END,
                ideology = CASE WHEN $5 THEN NULL WHEN $6 IS NULL THEN ideology ELSE $6 END,
                attitude = CASE WHEN $7 THEN NULL WHEN $8 IS NULL THEN attitude ELSE $8 END,
                position = CASE WHEN $9 THEN NULL WHEN $10 IS NULL THEN position ELSE $10 END,
                leader_character_id = CASE WHEN $11 THEN NULL WHEN $12 IS NULL THEN leader_character_id ELSE $12 END
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(matches!(description, Patch::Null))
        .bind(description.value().copied())
        .bind(matches!(ideology, Patch::Null))
        .bind(ideology.value().copied())
        .bind(matches!(attitude, Patch::Null))
        .bind(attitude.value().copied())
        .bind(matches!(position, Patch::Null))
        .bind(position.value().copied())
        .bind(matches!(leader_character_id, Patch::Null))
        .bind(leader_character_id.value().copied().copied())
        .fetch_one(&self.db).await.map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM forces WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
