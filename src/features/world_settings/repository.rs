use sqlx::PgPool;

use crate::common::{error::AppResult, patch::Patch};

use super::model::WorldSetting;

#[derive(Debug, Clone)]
pub struct WorldSettingRepository {
    db: PgPool,
}

impl WorldSettingRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        category: Option<&str>,
        name: &str,
        content: Option<&str>,
    ) -> AppResult<WorldSetting> {
        sqlx::query_as::<_, WorldSetting>(
            r#"INSERT INTO world_settings (novel_id, category, name, content)
               VALUES ($1, $2, $3, $4)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(category)
        .bind(name)
        .bind(content)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<WorldSetting>> {
        sqlx::query_as::<_, WorldSetting>("SELECT * FROM world_settings WHERE id = $1")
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
    ) -> AppResult<Vec<WorldSetting>> {
        sqlx::query_as::<_, WorldSetting>(
            "SELECT * FROM world_settings WHERE novel_id = $1 ORDER BY category, name LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM world_settings WHERE novel_id = $1")
                .bind(novel_id)
                .fetch_one(&self.db)
                .await?;
        Ok(count.0 as u32)
    }

    pub async fn update(
        &self,
        id: i32,
        name: Option<&str>,
        category: Patch<&str>,
        content: Patch<&str>,
    ) -> AppResult<WorldSetting> {
        sqlx::query_as::<_, WorldSetting>(
            r#"UPDATE world_settings SET
                name = COALESCE($2, name),
                category = CASE WHEN $3 THEN NULL WHEN $4 IS NULL THEN category ELSE $4 END,
                content = CASE WHEN $5 THEN NULL WHEN $6 IS NULL THEN content ELSE $6 END
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(matches!(category, Patch::Null))
        .bind(category.value().copied())
        .bind(matches!(content, Patch::Null))
        .bind(content.value().copied())
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM world_settings WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
