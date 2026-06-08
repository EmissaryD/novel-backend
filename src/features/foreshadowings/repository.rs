use sqlx::PgPool;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
};

use super::model::Foreshadowing;

#[derive(Debug, Clone)]
pub struct ForeshadowingRepository {
    db: PgPool,
}

impl ForeshadowingRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        title: &str,
        content: &str,
        category: Option<&str>,
        importance: Option<&str>,
        source_outline_id: Option<i32>,
        source_chapter_id: Option<i32>,
        source_text_excerpt: Option<&str>,
        expected_payoff: Option<&str>,
        payoff_outline_id: Option<i32>,
        payoff_chapter_id: Option<i32>,
        actual_payoff_text: Option<&str>,
        status: Option<&str>,
        related_character_id: Option<i32>,
        related_item_id: Option<i32>,
        notes: Option<&str>,
    ) -> AppResult<Foreshadowing> {
        sqlx::query_as::<_, Foreshadowing>(
            r#"INSERT INTO foreshadowings (
                novel_id, title, content, category, importance, source_outline_id, source_chapter_id,
                source_text_excerpt, expected_payoff, payoff_outline_id, payoff_chapter_id,
                actual_payoff_text, status, related_character_id, related_item_id, notes
               ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(title)
        .bind(content)
        .bind(category)
        .bind(importance.unwrap_or("medium"))
        .bind(source_outline_id)
        .bind(source_chapter_id)
        .bind(source_text_excerpt)
        .bind(expected_payoff)
        .bind(payoff_outline_id)
        .bind(payoff_chapter_id)
        .bind(actual_payoff_text)
        .bind(status.unwrap_or("planted"))
        .bind(related_character_id)
        .bind(related_item_id)
        .bind(notes)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Foreshadowing>> {
        sqlx::query_as::<_, Foreshadowing>("SELECT * FROM foreshadowings WHERE id = $1")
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
    ) -> AppResult<Vec<Foreshadowing>> {
        sqlx::query_as::<_, Foreshadowing>(
            "SELECT * FROM foreshadowings WHERE novel_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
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
            sqlx::query_as("SELECT COUNT(*) FROM foreshadowings WHERE novel_id = $1")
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

    pub async fn chapter_belongs_to_novel(
        &self,
        chapter_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Chapters, chapter_id, novel_id).await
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

    pub async fn item_belongs_to_novel(&self, item_id: i32, novel_id: i32) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Items, item_id, novel_id).await
    }

    pub async fn update(
        &self,
        id: i32,
        title: Option<&str>,
        content: Option<&str>,
        category: Option<&str>,
        importance: Option<&str>,
        source_outline_id: Option<i32>,
        source_chapter_id: Option<i32>,
        source_text_excerpt: Option<&str>,
        expected_payoff: Option<&str>,
        payoff_outline_id: Option<i32>,
        payoff_chapter_id: Option<i32>,
        actual_payoff_text: Option<&str>,
        status: Option<&str>,
        related_character_id: Option<i32>,
        related_item_id: Option<i32>,
        notes: Option<&str>,
    ) -> AppResult<Foreshadowing> {
        sqlx::query_as::<_, Foreshadowing>(
            r#"UPDATE foreshadowings SET
                title = COALESCE($2, title),
                content = COALESCE($3, content),
                category = COALESCE($4, category),
                importance = COALESCE($5, importance),
                source_outline_id = COALESCE($6, source_outline_id),
                source_chapter_id = COALESCE($7, source_chapter_id),
                source_text_excerpt = COALESCE($8, source_text_excerpt),
                expected_payoff = COALESCE($9, expected_payoff),
                payoff_outline_id = COALESCE($10, payoff_outline_id),
                payoff_chapter_id = COALESCE($11, payoff_chapter_id),
                actual_payoff_text = COALESCE($12, actual_payoff_text),
                status = COALESCE($13, status),
                related_character_id = COALESCE($14, related_character_id),
                related_item_id = COALESCE($15, related_item_id),
                notes = COALESCE($16, notes)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(title)
        .bind(content)
        .bind(category)
        .bind(importance)
        .bind(source_outline_id)
        .bind(source_chapter_id)
        .bind(source_text_excerpt)
        .bind(expected_payoff)
        .bind(payoff_outline_id)
        .bind(payoff_chapter_id)
        .bind(actual_payoff_text)
        .bind(status)
        .bind(related_character_id)
        .bind(related_item_id)
        .bind(notes)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM foreshadowings WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
