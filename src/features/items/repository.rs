use sqlx::PgPool;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
    patch::Patch,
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
        category: Patch<&str>,
        rarity: Patch<&str>,
        description: Patch<&str>,
        origin: Patch<&str>,
        ability: Patch<&str>,
        usage_rule: Patch<&str>,
        side_effect: Patch<&str>,
        current_owner_character_id: Patch<&i32>,
        current_owner_force_id: Patch<&i32>,
        current_location_id: Patch<&i32>,
        status: Option<&str>,
        cooldown_remaining: Option<i32>,
        max_cooldown: Option<i32>,
        durability: Option<i32>,
        max_durability: Option<i32>,
        level: Patch<&str>,
        is_plot_item: Option<bool>,
        first_appearance_chapter_id: Patch<&i32>,
        notes: Patch<&str>,
        state_change_chapter_id: Option<i32>,
    ) -> AppResult<Item> {
        let mut tx = self.db.begin().await?;
        let existing = sqlx::query_as::<_, Item>("SELECT * FROM items WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;

        let updated = sqlx::query_as::<_, Item>(
            r#"UPDATE items SET
                name = COALESCE($2, name),
                category = CASE WHEN $3 THEN NULL WHEN $4 IS NULL THEN category ELSE $4 END,
                rarity = CASE WHEN $5 THEN NULL WHEN $6 IS NULL THEN rarity ELSE $6 END,
                description = CASE WHEN $7 THEN NULL WHEN $8 IS NULL THEN description ELSE $8 END,
                origin = CASE WHEN $9 THEN NULL WHEN $10 IS NULL THEN origin ELSE $10 END,
                ability = CASE WHEN $11 THEN NULL WHEN $12 IS NULL THEN ability ELSE $12 END,
                usage_rule = CASE WHEN $13 THEN NULL WHEN $14 IS NULL THEN usage_rule ELSE $14 END,
                side_effect = CASE WHEN $15 THEN NULL WHEN $16 IS NULL THEN side_effect ELSE $16 END,
                current_owner_character_id = CASE WHEN $17 THEN NULL WHEN $18 IS NULL THEN current_owner_character_id ELSE $18 END,
                current_owner_force_id = CASE WHEN $19 THEN NULL WHEN $20 IS NULL THEN current_owner_force_id ELSE $20 END,
                current_location_id = CASE WHEN $21 THEN NULL WHEN $22 IS NULL THEN current_location_id ELSE $22 END,
                status = COALESCE($23, status),
                cooldown_remaining = COALESCE($24, cooldown_remaining),
                max_cooldown = COALESCE($25, max_cooldown),
                durability = COALESCE($26, durability),
                max_durability = COALESCE($27, max_durability),
                level = CASE WHEN $28 THEN NULL WHEN $29 IS NULL THEN level ELSE $29 END,
                is_plot_item = COALESCE($30, is_plot_item),
                first_appearance_chapter_id = CASE WHEN $31 THEN NULL WHEN $32 IS NULL THEN first_appearance_chapter_id ELSE $32 END,
                notes = CASE WHEN $33 THEN NULL WHEN $34 IS NULL THEN notes ELSE $34 END
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(matches!(category, Patch::Null))
        .bind(category.value().copied())
        .bind(matches!(rarity, Patch::Null))
        .bind(rarity.value().copied())
        .bind(matches!(description, Patch::Null))
        .bind(description.value().copied())
        .bind(matches!(origin, Patch::Null))
        .bind(origin.value().copied())
        .bind(matches!(ability, Patch::Null))
        .bind(ability.value().copied())
        .bind(matches!(usage_rule, Patch::Null))
        .bind(usage_rule.value().copied())
        .bind(matches!(side_effect, Patch::Null))
        .bind(side_effect.value().copied())
        .bind(matches!(current_owner_character_id, Patch::Null))
        .bind(current_owner_character_id.value().copied().copied())
        .bind(matches!(current_owner_force_id, Patch::Null))
        .bind(current_owner_force_id.value().copied().copied())
        .bind(matches!(current_location_id, Patch::Null))
        .bind(current_location_id.value().copied().copied())
        .bind(status)
        .bind(cooldown_remaining)
        .bind(max_cooldown)
        .bind(durability)
        .bind(max_durability)
        .bind(matches!(level, Patch::Null))
        .bind(level.value().copied())
        .bind(is_plot_item)
        .bind(matches!(first_appearance_chapter_id, Patch::Null))
        .bind(first_appearance_chapter_id.value().copied().copied())
        .bind(matches!(notes, Patch::Null))
        .bind(notes.value().copied())
        .fetch_one(&mut *tx)
        .await?;

        if should_log_item_state_change(&existing, &updated) {
            let note = item_state_change_note(&existing, &updated);
            sqlx::query(
                r#"INSERT INTO item_state_logs
                   (novel_id, item_id, chapter_id, from_status, to_status, action,
                    from_owner_character_id, to_owner_character_id,
                    from_owner_force_id, to_owner_force_id,
                    from_location_id, to_location_id, cooldown_remaining, durability, note)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)"#,
            )
            .bind(updated.novel_id)
            .bind(updated.id)
            .bind(state_change_chapter_id)
            .bind(existing.status.as_str())
            .bind(updated.status.as_str())
            .bind("manual_update")
            .bind(existing.current_owner_character_id)
            .bind(updated.current_owner_character_id)
            .bind(existing.current_owner_force_id)
            .bind(updated.current_owner_force_id)
            .bind(existing.current_location_id)
            .bind(updated.current_location_id)
            .bind(updated.cooldown_remaining)
            .bind(updated.durability)
            .bind(note.as_deref())
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(updated)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM items WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

fn should_log_item_state_change(before: &Item, after: &Item) -> bool {
    before.status != after.status
        || before.current_owner_character_id != after.current_owner_character_id
        || before.current_owner_force_id != after.current_owner_force_id
        || before.current_location_id != after.current_location_id
        || before.cooldown_remaining != after.cooldown_remaining
        || before.durability != after.durability
}

fn item_state_change_note(before: &Item, after: &Item) -> Option<String> {
    let mut changes = Vec::new();
    if before.status != after.status {
        changes.push("status");
    }
    if before.current_owner_character_id != after.current_owner_character_id {
        changes.push("owner_character");
    }
    if before.current_owner_force_id != after.current_owner_force_id {
        changes.push("owner_force");
    }
    if before.current_location_id != after.current_location_id {
        changes.push("location");
    }
    if before.cooldown_remaining != after.cooldown_remaining {
        changes.push("cooldown");
    }
    if before.durability != after.durability {
        changes.push("durability");
    }

    if changes.is_empty() {
        None
    } else {
        Some(format!("changed fields: {}", changes.join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::*;

    fn item() -> Item {
        let now = OffsetDateTime::now_utc();
        Item {
            id: 1,
            novel_id: 1,
            name: "key".to_string(),
            category: None,
            rarity: None,
            description: None,
            origin: None,
            ability: None,
            usage_rule: None,
            side_effect: None,
            current_owner_character_id: Some(1),
            current_owner_force_id: None,
            current_location_id: Some(1),
            status: "idle".to_string(),
            cooldown_remaining: 0,
            max_cooldown: 0,
            durability: 100,
            max_durability: 100,
            level: None,
            is_plot_item: false,
            first_appearance_chapter_id: None,
            notes: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn item_state_log_detects_tracked_changes() {
        let before = item();
        let mut after = before.clone();
        assert!(!should_log_item_state_change(&before, &after));

        after.status = "equipped".to_string();
        after.current_owner_character_id = Some(2);
        after.current_owner_force_id = Some(1);
        after.current_location_id = None;
        after.cooldown_remaining = 3;
        after.durability = 80;

        assert!(should_log_item_state_change(&before, &after));
        let note = item_state_change_note(&before, &after).expect("changes should have note");
        assert!(note.contains("status"));
        assert!(note.contains("owner_character"));
        assert!(note.contains("owner_force"));
        assert!(note.contains("location"));
        assert!(note.contains("cooldown"));
        assert!(note.contains("durability"));
    }
}
