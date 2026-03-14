use sqlx::PgPool;

use crate::common::error::AppResult;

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

    pub async fn find_by_novel(&self, novel_id: i32) -> AppResult<Option<Blueprint>> {
        sqlx::query_as::<_, Blueprint>("SELECT * FROM blueprints WHERE novel_id = $1")
            .bind(novel_id)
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

    pub async fn delete_messages(&self, blueprint_id: i32) -> AppResult<()> {
        sqlx::query("DELETE FROM concept_messages WHERE blueprint_id = $1")
            .bind(blueprint_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}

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

impl Default for BlueprintUpdates {
    fn default() -> Self {
        Self {
            title: None,
            initial_spark: None,
            genre: None,
            tone: None,
            prose_style: None,
            protagonist_name: None,
            protagonist_drive: None,
            protagonist_flaw: None,
            central_conflict: None,
            antagonist: None,
            inciting_incident: None,
            core_theme: None,
            working_titles: None,
            expected_chapters: None,
            final_blueprint: None,
            status: None,
        }
    }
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
        worldview: Option<&str>,
        outline: Option<&str>,
        total_chapters: Option<i32>,
    ) -> AppResult<crate::features::novels::Novel> {
        sqlx::query_as::<_, crate::features::novels::Novel>(
            r#"UPDATE novels SET
               name = COALESCE($2, name),
               description = COALESCE($3, description),
               genre = COALESCE($4, genre),
               worldview = COALESCE($5, worldview),
               outline = COALESCE($6, outline),
               total_chapters = COALESCE($7, total_chapters)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(novel_id)
        .bind(name)
        .bind(description)
        .bind(genre)
        .bind(worldview)
        .bind(outline)
        .bind(total_chapters)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }
}
