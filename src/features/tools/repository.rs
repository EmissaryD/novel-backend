use sqlx::PgPool;

use crate::common::error::{AppError, AppResult};

use super::model::AiTool;

#[derive(Debug, Clone)]
pub struct ToolRepository {
    db: PgPool,
}

impl ToolRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn list(&self) -> AppResult<Vec<AiTool>> {
        sqlx::query_as::<_, AiTool>("SELECT * FROM ai_tools ORDER BY is_builtin DESC, name ASC")
            .fetch_all(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn list_enabled(&self) -> AppResult<Vec<AiTool>> {
        sqlx::query_as::<_, AiTool>(
            "SELECT * FROM ai_tools WHERE is_enabled = TRUE ORDER BY is_builtin DESC, name ASC",
        )
        .fetch_all(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, id: i32) -> AppResult<Option<AiTool>> {
        sqlx::query_as::<_, AiTool>("SELECT * FROM ai_tools WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn find_by_name(&self, name: &str) -> AppResult<Option<AiTool>> {
        sqlx::query_as::<_, AiTool>("SELECT * FROM ai_tools WHERE name = $1")
            .bind(name)
            .fetch_optional(&self.db)
            .await
            .map_err(Into::into)
    }

    pub async fn create(
        &self,
        name: &str,
        description: &str,
        parameters: serde_json::Value,
    ) -> AppResult<AiTool> {
        sqlx::query_as::<_, AiTool>(
            r#"INSERT INTO ai_tools (name, description, parameters, is_builtin)
               VALUES ($1, $2, $3, FALSE)
               RETURNING *"#,
        )
        .bind(name)
        .bind(description)
        .bind(parameters)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn update(
        &self,
        id: i32,
        description: Option<String>,
        parameters: Option<serde_json::Value>,
        is_enabled: Option<bool>,
    ) -> AppResult<AiTool> {
        sqlx::query_as::<_, AiTool>(
            r#"UPDATE ai_tools SET
               description = COALESCE($2, description),
               parameters = COALESCE($3, parameters),
               is_enabled = COALESCE($4, is_enabled)
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(description)
        .bind(parameters)
        .bind(is_enabled)
        .fetch_one(&self.db)
        .await
        .map_err(Into::into)
    }

    pub async fn delete(&self, id: i32) -> AppResult<()> {
        let result = sqlx::query("DELETE FROM ai_tools WHERE id = $1 AND is_builtin = FALSE")
            .bind(id)
            .execute(&self.db)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::bad_request("无法删除内置工具或工具不存在"));
        }

        Ok(())
    }
}
