use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
    patch::Patch,
};

use super::model::{Novel, WritingConfig};

#[derive(Debug, Clone)]
pub struct NovelRepository {
    db: PgPool,
}

impl NovelRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        user_id: Uuid,
        name: &str,
        description: Option<&str>,
        genre: Option<&str>,
        topic: Option<&str>,
        worldview: Option<&str>,
        outline: Option<&str>,
        total_chapters: i32,
    ) -> AppResult<Novel> {
        sqlx::query_as::<_, Novel>(
            r#"INSERT INTO novels (user_id, name, description, genre, topic, worldview, outline, total_chapters)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
               RETURNING *"#,
        )
        .bind(user_id)
        .bind(name)
        .bind(description)
        .bind(genre)
        .bind(topic)
        .bind(worldview)
        .bind(outline)
        .bind(total_chapters)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Novel>> {
        sqlx::query_as::<_, Novel>("SELECT * FROM novels WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn list_by_user_paginated(
        &self,
        user_id: Uuid,
        limit: u32,
        offset: u32,
    ) -> AppResult<Vec<Novel>> {
        sqlx::query_as::<_, Novel>(
            "SELECT * FROM novels WHERE user_id = $1 ORDER BY updated_at DESC LIMIT $2 OFFSET $3",
        )
        .bind(user_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_user(&self, user_id: Uuid) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM novels WHERE user_id = $1")
            .bind(user_id)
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
        genre: Patch<&str>,
        topic: Patch<&str>,
        worldview: Patch<&str>,
        outline: Patch<&str>,
        protagonist_id: Patch<&i32>,
        status: Option<&str>,
        total_chapters: Option<i32>,
    ) -> AppResult<Novel> {
        sqlx::query_as::<_, Novel>(
            r#"UPDATE novels SET
                name = COALESCE($2, name),
                description = CASE WHEN $3 THEN NULL WHEN $4 IS NULL THEN description ELSE $4 END,
                genre = CASE WHEN $5 THEN NULL WHEN $6 IS NULL THEN genre ELSE $6 END,
                topic = CASE WHEN $7 THEN NULL WHEN $8 IS NULL THEN topic ELSE $8 END,
                worldview = CASE WHEN $9 THEN NULL WHEN $10 IS NULL THEN worldview ELSE $10 END,
                outline = CASE WHEN $11 THEN NULL WHEN $12 IS NULL THEN outline ELSE $12 END,
                protagonist_id = CASE WHEN $13 THEN NULL WHEN $14 IS NULL THEN protagonist_id ELSE $14 END,
                status = COALESCE($15, status),
                total_chapters = COALESCE($16, total_chapters)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(matches!(description, Patch::Null))
        .bind(description.value().copied())
        .bind(matches!(genre, Patch::Null))
        .bind(genre.value().copied())
        .bind(matches!(topic, Patch::Null))
        .bind(topic.value().copied())
        .bind(matches!(worldview, Patch::Null))
        .bind(worldview.value().copied())
        .bind(matches!(outline, Patch::Null))
        .bind(outline.value().copied())
        .bind(matches!(protagonist_id, Patch::Null))
        .bind(protagonist_id.value().copied().copied())
        .bind(status)
        .bind(total_chapters)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM novels WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    // ── WritingConfig ──

    pub async fn get_writing_config(&self, novel_id: i32) -> AppResult<Option<WritingConfig>> {
        sqlx::query_as::<_, WritingConfig>("SELECT * FROM writing_configs WHERE novel_id = $1")
            .bind(novel_id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn upsert_writing_config(
        &self,
        novel_id: i32,
        language: Option<&str>,
        style: Patch<&str>,
        tense: Patch<&str>,
        perspective: Patch<&str>,
        target_words_per_chapter: Option<i32>,
        model_name: Patch<&str>,
        temperature: Patch<&rust_decimal::Decimal>,
        extra_prompt: Patch<&str>,
    ) -> AppResult<WritingConfig> {
        sqlx::query_as::<_, WritingConfig>(
            r#"INSERT INTO writing_configs (novel_id, language, style, tense, perspective, target_words_per_chapter, model_name, temperature, extra_prompt)
               VALUES ($1, COALESCE($2, 'zh-CN'), $3, $4, $5, COALESCE($6, 3000), $7, $8, $9)
               ON CONFLICT (novel_id) DO UPDATE SET
                 language = COALESCE($2, writing_configs.language),
                 style = CASE WHEN $10 THEN NULL WHEN $3 IS NULL THEN writing_configs.style ELSE $3 END,
                 tense = CASE WHEN $11 THEN NULL WHEN $4 IS NULL THEN writing_configs.tense ELSE $4 END,
                 perspective = CASE WHEN $12 THEN NULL WHEN $5 IS NULL THEN writing_configs.perspective ELSE $5 END,
                 target_words_per_chapter = COALESCE($6, writing_configs.target_words_per_chapter),
                 model_name = CASE WHEN $13 THEN NULL WHEN $7 IS NULL THEN writing_configs.model_name ELSE $7 END,
                 temperature = CASE WHEN $14 THEN NULL WHEN $8 IS NULL THEN writing_configs.temperature ELSE $8 END,
                 extra_prompt = CASE WHEN $15 THEN NULL WHEN $9 IS NULL THEN writing_configs.extra_prompt ELSE $9 END
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(language)
        .bind(style.value().copied())
        .bind(tense.value().copied())
        .bind(perspective.value().copied())
        .bind(target_words_per_chapter)
        .bind(model_name.value().copied())
        .bind(temperature.value().copied().copied())
        .bind(extra_prompt.value().copied())
        .bind(matches!(style, Patch::Null))
        .bind(matches!(tense, Patch::Null))
        .bind(matches!(perspective, Patch::Null))
        .bind(matches!(model_name, Patch::Null))
        .bind(matches!(temperature, Patch::Null))
        .bind(matches!(extra_prompt, Patch::Null))
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }
}
