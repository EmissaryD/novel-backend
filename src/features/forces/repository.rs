use sqlx::PgPool;

use super::model::Force;
use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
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
        description: Option<&str>,
        ideology: Option<&str>,
        attitude: Option<&str>,
        position: Option<&str>,
        leader_character_id: Option<i32>,
    ) -> AppResult<Force> {
        sqlx::query_as::<_, Force>(
            r#"UPDATE forces SET
                name = COALESCE($2, name), description = COALESCE($3, description),
                ideology = COALESCE($4, ideology), attitude = COALESCE($5, attitude),
                position = COALESCE($6, position), leader_character_id = COALESCE($7, leader_character_id)
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id).bind(name).bind(description).bind(ideology).bind(attitude).bind(position).bind(leader_character_id)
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
