use sqlx::PgPool;

use crate::common::{
    error::AppResult,
    ownership::{NovelScopedTable, row_belongs_to_novel},
    patch::Patch,
};

use super::model::{Character, CharacterRelationship};

#[derive(Debug, Clone)]
pub struct CharacterRepository {
    db: PgPool,
}

impl CharacterRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(
        &self,
        novel_id: i32,
        name: &str,
        gender: Option<&str>,
        age: Option<i32>,
        identity: Option<&str>,
        nickname: Option<&str>,
        personality: Option<&str>,
        appearance: Option<&str>,
        background: Option<&str>,
        goal: Option<&str>,
        secret: Option<&str>,
        ability: Option<&str>,
        level: Option<&str>,
        force_id: Option<i32>,
        attitude_to_protagonist: Option<&str>,
        position: Option<&str>,
        is_protagonist: bool,
        is_important: bool,
    ) -> AppResult<Character> {
        sqlx::query_as::<_, Character>(
            r#"INSERT INTO characters (novel_id, name, gender, age, identity, nickname, personality, appearance, background, goal, secret, ability, level, force_id, attitude_to_protagonist, position, is_protagonist, is_important)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
               RETURNING *"#,
        )
        .bind(novel_id).bind(name).bind(gender).bind(age).bind(identity).bind(nickname)
        .bind(personality).bind(appearance).bind(background).bind(goal).bind(secret)
        .bind(ability).bind(level).bind(force_id).bind(attitude_to_protagonist).bind(position)
        .bind(is_protagonist).bind(is_important)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Character>> {
        sqlx::query_as::<_, Character>("SELECT * FROM characters WHERE id = $1")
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
    ) -> AppResult<Vec<Character>> {
        sqlx::query_as::<_, Character>(
            "SELECT * FROM characters WHERE novel_id = $1 ORDER BY is_protagonist DESC, is_important DESC, id LIMIT $2 OFFSET $3",
        )
        .bind(novel_id)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn count_by_novel(&self, novel_id: i32) -> AppResult<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM characters WHERE novel_id = $1")
            .bind(novel_id)
            .fetch_one(&self.db)
            .await?;
        Ok(count.0 as u32)
    }

    pub async fn force_belongs_to_novel(&self, force_id: i32, novel_id: i32) -> AppResult<bool> {
        row_belongs_to_novel(&self.db, NovelScopedTable::Forces, force_id, novel_id).await
    }

    pub async fn update(
        &self,
        id: i32,
        name: Option<&str>,
        gender: Patch<&str>,
        age: Patch<&i32>,
        identity: Patch<&str>,
        nickname: Patch<&str>,
        personality: Patch<&str>,
        appearance: Patch<&str>,
        background: Patch<&str>,
        goal: Patch<&str>,
        secret: Patch<&str>,
        ability: Patch<&str>,
        level: Patch<&str>,
        force_id: Patch<&i32>,
        attitude_to_protagonist: Patch<&str>,
        position: Patch<&str>,
        is_protagonist: Option<bool>,
        is_important: Option<bool>,
    ) -> AppResult<Character> {
        sqlx::query_as::<_, Character>(
            r#"UPDATE characters SET
                name = COALESCE($2, name),
                gender = CASE WHEN $3 THEN NULL WHEN $4 IS NULL THEN gender ELSE $4 END,
                age = CASE WHEN $5 THEN NULL WHEN $6 IS NULL THEN age ELSE $6 END,
                identity = CASE WHEN $7 THEN NULL WHEN $8 IS NULL THEN identity ELSE $8 END,
                nickname = CASE WHEN $9 THEN NULL WHEN $10 IS NULL THEN nickname ELSE $10 END,
                personality = CASE WHEN $11 THEN NULL WHEN $12 IS NULL THEN personality ELSE $12 END,
                appearance = CASE WHEN $13 THEN NULL WHEN $14 IS NULL THEN appearance ELSE $14 END,
                background = CASE WHEN $15 THEN NULL WHEN $16 IS NULL THEN background ELSE $16 END,
                goal = CASE WHEN $17 THEN NULL WHEN $18 IS NULL THEN goal ELSE $18 END,
                secret = CASE WHEN $19 THEN NULL WHEN $20 IS NULL THEN secret ELSE $20 END,
                ability = CASE WHEN $21 THEN NULL WHEN $22 IS NULL THEN ability ELSE $22 END,
                level = CASE WHEN $23 THEN NULL WHEN $24 IS NULL THEN level ELSE $24 END,
                force_id = CASE WHEN $25 THEN NULL WHEN $26 IS NULL THEN force_id ELSE $26 END,
                attitude_to_protagonist = CASE WHEN $27 THEN NULL WHEN $28 IS NULL THEN attitude_to_protagonist ELSE $28 END,
                position = CASE WHEN $29 THEN NULL WHEN $30 IS NULL THEN position ELSE $30 END,
                is_protagonist = COALESCE($31, is_protagonist),
                is_important = COALESCE($32, is_important)
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(name)
        .bind(matches!(gender, Patch::Null))
        .bind(gender.value().copied())
        .bind(matches!(age, Patch::Null))
        .bind(age.value().copied().copied())
        .bind(matches!(identity, Patch::Null))
        .bind(identity.value().copied())
        .bind(matches!(nickname, Patch::Null))
        .bind(nickname.value().copied())
        .bind(matches!(personality, Patch::Null))
        .bind(personality.value().copied())
        .bind(matches!(appearance, Patch::Null))
        .bind(appearance.value().copied())
        .bind(matches!(background, Patch::Null))
        .bind(background.value().copied())
        .bind(matches!(goal, Patch::Null))
        .bind(goal.value().copied())
        .bind(matches!(secret, Patch::Null))
        .bind(secret.value().copied())
        .bind(matches!(ability, Patch::Null))
        .bind(ability.value().copied())
        .bind(matches!(level, Patch::Null))
        .bind(level.value().copied())
        .bind(matches!(force_id, Patch::Null))
        .bind(force_id.value().copied().copied())
        .bind(matches!(attitude_to_protagonist, Patch::Null))
        .bind(attitude_to_protagonist.value().copied())
        .bind(matches!(position, Patch::Null))
        .bind(position.value().copied())
        .bind(is_protagonist)
        .bind(is_important)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM characters WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    // ── Relationships ──

    pub async fn create_relationship(
        &self,
        novel_id: i32,
        character_id: i32,
        related_character_id: i32,
        relation_type: Option<&str>,
        description: Option<&str>,
        intimacy: i32,
    ) -> AppResult<CharacterRelationship> {
        sqlx::query_as::<_, CharacterRelationship>(
            r#"INSERT INTO character_relationships (novel_id, character_id, related_character_id, relation_type, description, intimacy)
               VALUES ($1,$2,$3,$4,$5,$6) RETURNING *"#,
        )
        .bind(novel_id).bind(character_id).bind(related_character_id)
        .bind(relation_type).bind(description).bind(intimacy)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn list_relationships(
        &self,
        novel_id: i32,
        character_id: i32,
    ) -> AppResult<Vec<CharacterRelationship>> {
        sqlx::query_as::<_, CharacterRelationship>(
            "SELECT * FROM character_relationships WHERE novel_id = $1 AND (character_id = $2 OR related_character_id = $2) ORDER BY id",
        )
        .bind(novel_id).bind(character_id)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_relationship_by_id(
        &self,
        id: i32,
    ) -> AppResult<Option<CharacterRelationship>> {
        sqlx::query_as::<_, CharacterRelationship>(
            "SELECT * FROM character_relationships WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn update_relationship(
        &self,
        id: i32,
        relation_type: Option<&str>,
        description: Option<&str>,
        intimacy: Option<i32>,
    ) -> AppResult<CharacterRelationship> {
        sqlx::query_as::<_, CharacterRelationship>(
            r#"UPDATE character_relationships SET
                relation_type = COALESCE($2, relation_type),
                description = COALESCE($3, description),
                intimacy = COALESCE($4, intimacy)
               WHERE id = $1 RETURNING *"#,
        )
        .bind(id)
        .bind(relation_type)
        .bind(description)
        .bind(intimacy)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete_relationship(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM character_relationships WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
