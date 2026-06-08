use sqlx::PgPool;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
};

use super::model::Item;

#[derive(Debug, Clone)]
pub struct ItemRepository {
    db: PgPool,
}

impl ItemRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        name: &str,
        category: Option<&str>,
        rarity: Option<&str>,
        description: Option<&str>,
        origin: Option<&str>,
        ability: Option<&str>,
        usage_rule: Option<&str>,
        side_effect: Option<&str>,
        current_owner_character_id: Option<i32>,
        current_owner_force_id: Option<i32>,
        current_location_id: Option<i32>,
        status: Option<&str>,
        cooldown_remaining: Option<i32>,
        max_cooldown: Option<i32>,
        durability: Option<i32>,
        max_durability: Option<i32>,
        level: Option<&str>,
        is_plot_item: Option<bool>,
        first_appearance_chapter_id: Option<i32>,
        notes: Option<&str>,
    ) -> AppResult<Item> {
        sqlx::query_as::<_, Item>(
            r#"INSERT INTO items (
                novel_id, name, category, rarity, description, origin, ability, usage_rule,
                side_effect, current_owner_character_id, current_owner_force_id, current_location_id,
                status, cooldown_remaining, max_cooldown, durability, max_durability, level,
                is_plot_item, first_appearance_chapter_id, notes
               ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21)
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(name)
        .bind(category)
        .bind(rarity)
        .bind(description)
        .bind(origin)
        .bind(ability)
        .bind(usage_rule)
        .bind(side_effect)
        .bind(current_owner_character_id)
        .bind(current_owner_force_id)
        .bind(current_location_id)
        .bind(status.unwrap_or("idle"))
        .bind(cooldown_remaining.unwrap_or(0))
        .bind(max_cooldown.unwrap_or(0))
        .bind(durability.unwrap_or(100))
        .bind(max_durability.unwrap_or(100))
        .bind(level)
        .bind(is_plot_item.unwrap_or(false))
        .bind(first_appearance_chapter_id)
        .bind(notes)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Item>> {
        sqlx::query_as::<_, Item>("SELECT * FROM items WHERE id = $1")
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
    ) -> AppResult<Vec<Item>> {
        sqlx::query_as::<_, Item>(
            "SELECT * FROM items WHERE novel_id = $1 ORDER BY name LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM items WHERE novel_id = $1")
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

    pub async fn force_belongs_to_novel(&self, force_id: i32, novel_id: i32) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Forces, force_id, novel_id).await
    }

    pub async fn location_belongs_to_novel(
        &self,
        location_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Locations, location_id, novel_id).await
    }

    pub async fn chapter_belongs_to_novel(
        &self,
        chapter_id: i32,
        novel_id: i32,
    ) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Chapters, chapter_id, novel_id).await
    }

    pub async fn update(
        &self,
        id: i32,
        name: Option<&str>,
        category: Option<&str>,
        rarity: Option<&str>,
        description: Option<&str>,
        origin: Option<&str>,
        ability: Option<&str>,
        usage_rule: Option<&str>,
        side_effect: Option<&str>,
        current_owner_character_id: Option<i32>,
        current_owner_force_id: Option<i32>,
        current_location_id: Option<i32>,
        status: Option<&str>,
        cooldown_remaining: Option<i32>,
        max_cooldown: Option<i32>,
        durability: Option<i32>,
        max_durability: Option<i32>,
        level: Option<&str>,
        is_plot_item: Option<bool>,
        first_appearance_chapter_id: Option<i32>,
        notes: Option<&str>,
    ) -> AppResult<Item> {
        sqlx::query_as::<_, Item>(
            r#"UPDATE items SET
                name = COALESCE($2, name),
                category = COALESCE($3, category),
                rarity = COALESCE($4, rarity),
                description = COALESCE($5, description),
                origin = COALESCE($6, origin),
                ability = COALESCE($7, ability),
                usage_rule = COALESCE($8, usage_rule),
                side_effect = COALESCE($9, side_effect),
                current_owner_character_id = COALESCE($10, current_owner_character_id),
                current_owner_force_id = COALESCE($11, current_owner_force_id),
                current_location_id = COALESCE($12, current_location_id),
                status = COALESCE($13, status),
                cooldown_remaining = COALESCE($14, cooldown_remaining),
                max_cooldown = COALESCE($15, max_cooldown),
                durability = COALESCE($16, durability),
                max_durability = COALESCE($17, max_durability),
                level = COALESCE($18, level),
                is_plot_item = COALESCE($19, is_plot_item),
                first_appearance_chapter_id = COALESCE($20, first_appearance_chapter_id),
                notes = COALESCE($21, notes)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(category)
        .bind(rarity)
        .bind(description)
        .bind(origin)
        .bind(ability)
        .bind(usage_rule)
        .bind(side_effect)
        .bind(current_owner_character_id)
        .bind(current_owner_force_id)
        .bind(current_location_id)
        .bind(status)
        .bind(cooldown_remaining)
        .bind(max_cooldown)
        .bind(durability)
        .bind(max_durability)
        .bind(level)
        .bind(is_plot_item)
        .bind(first_appearance_chapter_id)
        .bind(notes)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM items WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
