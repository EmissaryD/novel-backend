use sqlx::PgPool;

use crate::common::{error::AppResult, patch::Patch};

use super::model::{Blueprint, ConceptMessage};

#[derive(Debug, Clone)]
pub struct BlueprintRepository {
    db: PgPool,
}

impl BlueprintRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create(&self, novel_id: i32) -> AppResult<Blueprint> {
        sqlx::query_as::<_, Blueprint>(
            r#"INSERT INTO blueprints (novel_id)
               VALUES ($1)
               RETURNING *"#,
        )
        .bind(novel_id)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<Blueprint>> {
        sqlx::query_as::<_, Blueprint>("SELECT * FROM blueprints WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn list_by_novel(&self, novel_id: i32) -> AppResult<Vec<Blueprint>> {
        sqlx::query_as::<_, Blueprint>(
            "SELECT * FROM blueprints WHERE novel_id = $1 ORDER BY created_at DESC",
        )
        .bind(novel_id)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn update(&self, id: i32, updates: BlueprintUpdates) -> AppResult<Blueprint> {
        sqlx::query_as::<_, Blueprint>(
            r#"UPDATE blueprints SET
               title = COALESCE($2, title),
               initial_spark = COALESCE($3, initial_spark),
               genre = COALESCE($4, genre),
               tone = COALESCE($5, tone),
               prose_style = COALESCE($6, prose_style),
               protagonist_name = COALESCE($7, protagonist_name),
               protagonist_drive = COALESCE($8, protagonist_drive),
               protagonist_flaw = COALESCE($9, protagonist_flaw),
               central_conflict = COALESCE($10, central_conflict),
               antagonist = COALESCE($11, antagonist),
               inciting_incident = COALESCE($12, inciting_incident),
               core_theme = COALESCE($13, core_theme),
               working_titles = COALESCE($14, working_titles),
               expected_chapters = COALESCE($15, expected_chapters),
               final_blueprint = COALESCE($16, final_blueprint),
               status = COALESCE($17, status)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(updates.title)
        .bind(updates.initial_spark)
        .bind(updates.genre)
        .bind(updates.tone)
        .bind(updates.prose_style)
        .bind(updates.protagonist_name)
        .bind(updates.protagonist_drive)
        .bind(updates.protagonist_flaw)
        .bind(updates.central_conflict)
        .bind(updates.antagonist)
        .bind(updates.inciting_incident)
        .bind(updates.core_theme)
        .bind(updates.working_titles)
        .bind(updates.expected_chapters)
        .bind(updates.final_blueprint)
        .bind(updates.status)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn update_patch(
        &self,
        id: i32,
        updates: BlueprintPatchUpdates,
    ) -> AppResult<Blueprint> {
        sqlx::query_as::<_, Blueprint>(
            r#"UPDATE blueprints SET
               title = CASE WHEN $2 THEN NULL WHEN $3 IS NULL THEN title ELSE $3 END,
               initial_spark = CASE WHEN $4 THEN NULL WHEN $5 IS NULL THEN initial_spark ELSE $5 END,
               genre = CASE WHEN $6 THEN NULL WHEN $7 IS NULL THEN genre ELSE $7 END,
               tone = CASE WHEN $8 THEN NULL WHEN $9 IS NULL THEN tone ELSE $9 END,
               prose_style = CASE WHEN $10 THEN NULL WHEN $11 IS NULL THEN prose_style ELSE $11 END,
               protagonist_name = CASE WHEN $12 THEN NULL WHEN $13 IS NULL THEN protagonist_name ELSE $13 END,
               protagonist_drive = CASE WHEN $14 THEN NULL WHEN $15 IS NULL THEN protagonist_drive ELSE $15 END,
               protagonist_flaw = CASE WHEN $16 THEN NULL WHEN $17 IS NULL THEN protagonist_flaw ELSE $17 END,
               central_conflict = CASE WHEN $18 THEN NULL WHEN $19 IS NULL THEN central_conflict ELSE $19 END,
               antagonist = CASE WHEN $20 THEN NULL WHEN $21 IS NULL THEN antagonist ELSE $21 END,
               inciting_incident = CASE WHEN $22 THEN NULL WHEN $23 IS NULL THEN inciting_incident ELSE $23 END,
               core_theme = CASE WHEN $24 THEN NULL WHEN $25 IS NULL THEN core_theme ELSE $25 END,
               working_titles = CASE WHEN $26 THEN NULL WHEN $27 IS NULL THEN working_titles ELSE $27 END,
               expected_chapters = CASE WHEN $28 THEN NULL WHEN $29 IS NULL THEN expected_chapters ELSE $29 END,
               final_blueprint = CASE WHEN $30 THEN NULL WHEN $31 IS NULL THEN final_blueprint ELSE $31 END,
               status = COALESCE($32, status)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(matches!(&updates.title, Patch::Null))
        .bind(updates.title.value().map(String::as_str))
        .bind(matches!(&updates.initial_spark, Patch::Null))
        .bind(updates.initial_spark.value().map(String::as_str))
        .bind(matches!(&updates.genre, Patch::Null))
        .bind(updates.genre.value().map(String::as_str))
        .bind(matches!(&updates.tone, Patch::Null))
        .bind(updates.tone.value().map(String::as_str))
        .bind(matches!(&updates.prose_style, Patch::Null))
        .bind(updates.prose_style.value().map(String::as_str))
        .bind(matches!(&updates.protagonist_name, Patch::Null))
        .bind(updates.protagonist_name.value().map(String::as_str))
        .bind(matches!(&updates.protagonist_drive, Patch::Null))
        .bind(updates.protagonist_drive.value().map(String::as_str))
        .bind(matches!(&updates.protagonist_flaw, Patch::Null))
        .bind(updates.protagonist_flaw.value().map(String::as_str))
        .bind(matches!(&updates.central_conflict, Patch::Null))
        .bind(updates.central_conflict.value().map(String::as_str))
        .bind(matches!(&updates.antagonist, Patch::Null))
        .bind(updates.antagonist.value().map(String::as_str))
        .bind(matches!(&updates.inciting_incident, Patch::Null))
        .bind(updates.inciting_incident.value().map(String::as_str))
        .bind(matches!(&updates.core_theme, Patch::Null))
        .bind(updates.core_theme.value().map(String::as_str))
        .bind(matches!(&updates.working_titles, Patch::Null))
        .bind(updates.working_titles.value().cloned())
        .bind(matches!(&updates.expected_chapters, Patch::Null))
        .bind(updates.expected_chapters.value().copied())
        .bind(matches!(&updates.final_blueprint, Patch::Null))
        .bind(updates.final_blueprint.value().map(String::as_str))
        .bind(updates.status)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM blueprints WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    // ── Concept Messages ──

    pub async fn create_message(
        &self,
        blueprint_id: i32,
        role: &str,
        content: &str,
        checklist_snapshot: Option<serde_json::Value>,
    ) -> AppResult<ConceptMessage> {
        sqlx::query_as::<_, ConceptMessage>(
            r#"INSERT INTO concept_messages (blueprint_id, role, content, checklist_snapshot)
               VALUES ($1, $2, $3, $4)
               RETURNING *"#,
        )
        .bind(blueprint_id)
        .bind(role)
        .bind(content)
        .bind(checklist_snapshot)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn list_messages(&self, blueprint_id: i32) -> AppResult<Vec<ConceptMessage>> {
        sqlx::query_as::<_, ConceptMessage>(
            "SELECT * FROM concept_messages WHERE blueprint_id = $1 ORDER BY created_at ASC",
        )
        .bind(blueprint_id)
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }
}

#[derive(Default)]
pub struct BlueprintUpdates {
    pub title: Option<String>,
    pub initial_spark: Option<String>,
    pub genre: Option<String>,
    pub tone: Option<String>,
    pub prose_style: Option<String>,
    pub protagonist_name: Option<String>,
    pub protagonist_drive: Option<String>,
    pub protagonist_flaw: Option<String>,
    pub central_conflict: Option<String>,
    pub antagonist: Option<String>,
    pub inciting_incident: Option<String>,
    pub core_theme: Option<String>,
    pub working_titles: Option<Vec<String>>,
    pub expected_chapters: Option<i32>,
    pub final_blueprint: Option<String>,
    pub status: Option<String>,
}

#[derive(Default)]
pub struct BlueprintPatchUpdates {
    pub title: Patch<String>,
    pub initial_spark: Patch<String>,
    pub genre: Patch<String>,
    pub tone: Patch<String>,
    pub prose_style: Patch<String>,
    pub protagonist_name: Patch<String>,
    pub protagonist_drive: Patch<String>,
    pub protagonist_flaw: Patch<String>,
    pub central_conflict: Patch<String>,
    pub antagonist: Patch<String>,
    pub inciting_incident: Patch<String>,
    pub core_theme: Patch<String>,
    pub working_titles: Patch<Vec<String>>,
    pub expected_chapters: Patch<i32>,
    pub final_blueprint: Patch<String>,
    pub status: Option<String>,
}

impl BlueprintRepository {
    /// 查找关联的小说
    pub async fn find_novel_by_id(
        &self,
        novel_id: i32,
    ) -> AppResult<Option<crate::features::novels::Novel>> {
        sqlx::query_as::<_, crate::features::novels::Novel>("SELECT * FROM novels WHERE id = $1")
            .bind(novel_id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    /// 从蓝图更新小说信息
    pub async fn update_novel_from_blueprint(
        &self,
        novel_id: i32,
        name: Option<&str>,
        description: Option<&str>,
        genre: Option<&str>,
        topic: Option<&str>,
        worldview: Option<&str>,
        outline: Option<&str>,
        total_chapters: Option<i32>,
    ) -> AppResult<crate::features::novels::Novel> {
        sqlx::query_as::<_, crate::features::novels::Novel>(
            r#"UPDATE novels SET
               name = COALESCE($2, name),
               description = COALESCE($3, description),
               genre = COALESCE($4, genre),
               topic = COALESCE($5, topic),
               worldview = COALESCE($6, worldview),
               outline = COALESCE($7, outline),
               total_chapters = COALESCE($8, total_chapters)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(novel_id)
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
}
