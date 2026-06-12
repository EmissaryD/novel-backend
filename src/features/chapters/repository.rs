use sqlx::PgPool;

use super::model::{Chapter, ChapterVersion};
use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
    patch::Patch,
};

#[derive(Debug, Clone)]
pub struct ChapterRepository {
    db: PgPool,
}

impl ChapterRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        chapter_index: i32,
        outline_id: Option<i32>,
        title: Option<&str>,
        summary: Option<&str>,
        main_text: Option<&str>,
        status: &str,
    ) -> AppResult<Chapter> {
        let word_count = main_text.map(|t| t.chars().count() as i32).unwrap_or(0);
        sqlx::query_as::<_, Chapter>(
            r#"INSERT INTO chapters (novel_id, chapter_index, outline_id, title, summary, main_text, word_count, status)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING *"#,
        )
        .bind(novel_id).bind(chapter_index).bind(outline_id).bind(title)
        .bind(summary).bind(main_text).bind(word_count).bind(status)
        .fetch_one(&self.db).await.map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Chapter>> {
        sqlx::query_as::<_, Chapter>("SELECT * FROM chapters WHERE id = $1")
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
    ) -> AppResult<Vec<Chapter>> {
        sqlx::query_as::<_, Chapter>(
            "SELECT * FROM chapters WHERE novel_id = $1 ORDER BY chapter_index LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM chapters WHERE novel_id = $1")
            .bind(novel_id)
            .fetch_one(&self.db)
            .await?;
        Ok(count.0 as u32)
    }

    pub async fn outline_belongs_to_novel(
        &self,
        outline_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Outlines, outline_id, novel_id).await
    }

    pub async fn update(
        &self,
        id: i32,
        chapter_index: Option<i32>,
        outline_id: Patch<&i32>,
        title: Patch<&str>,
        summary: Patch<&str>,
        main_text: Patch<&str>,
        status: Option<&str>,
    ) -> AppResult<Chapter> {
        let version_changed = !summary.is_missing() || !main_text.is_missing();
        let main_text_word_count = main_text.value().map(|text| text.chars().count() as i32);
        let outline_id_value = outline_id.value().copied().copied();
        let title_value = title.value().copied();
        let summary_value = summary.value().copied();
        let main_text_value = main_text.value().copied();

        let mut tx = self.db.begin().await?;
        let chapter = sqlx::query_as::<_, Chapter>(
            r#"UPDATE chapters SET
                chapter_index = COALESCE($2, chapter_index),
                outline_id = CASE WHEN $3 THEN NULL WHEN $4 IS NULL THEN outline_id ELSE $4 END,
                title = CASE WHEN $5 THEN NULL WHEN $6 IS NULL THEN title ELSE $6 END,
                summary = CASE WHEN $7 THEN NULL WHEN $8 IS NULL THEN summary ELSE $8 END,
                main_text = CASE WHEN $9 THEN NULL WHEN $10 IS NULL THEN main_text ELSE $10 END,
                word_count = CASE WHEN $9 THEN 0 WHEN $10 IS NULL THEN word_count ELSE $11 END,
                status = COALESCE($12, status),
                version = CASE WHEN $13 THEN version + 1 ELSE version END
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(chapter_index)
        .bind(matches!(outline_id, Patch::Null))
        .bind(outline_id_value)
        .bind(matches!(title, Patch::Null))
        .bind(title_value)
        .bind(matches!(summary, Patch::Null))
        .bind(summary_value)
        .bind(matches!(main_text, Patch::Null))
        .bind(main_text_value)
        .bind(main_text_word_count)
        .bind(status)
        .bind(version_changed)
        .fetch_one(&mut *tx)
        .await?;

        if version_changed {
            sqlx::query(
                r#"INSERT INTO chapter_versions
                   (chapter_id, version, main_text, summary, change_note, model_name, prompt)
                   VALUES ($1, $2, $3, $4, $5, $6, $7)
                   ON CONFLICT (chapter_id, version) DO NOTHING"#,
            )
            .bind(chapter.id)
            .bind(chapter.version)
            .bind(chapter.main_text.as_deref())
            .bind(chapter.summary.as_deref())
            .bind("manual update")
            .bind(Option::<&str>::None)
            .bind("chapters.update")
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(chapter)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM chapters WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    // ── Versions ──

    pub async fn list_versions(&self, chapter_id: i32) -> AppResult<Vec<ChapterVersion>> {
        sqlx::query_as::<_, ChapterVersion>(
            "SELECT * FROM chapter_versions WHERE chapter_id = $1 ORDER BY version DESC",
        )
        .bind(chapter_id)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn get_version(
        &self,
        chapter_id: i32,
        version: i32,
    ) -> AppResult<Option<ChapterVersion>> {
        sqlx::query_as::<_, ChapterVersion>(
            "SELECT * FROM chapter_versions WHERE chapter_id = $1 AND version = $2",
        )
        .bind(chapter_id)
        .bind(version)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }
}
