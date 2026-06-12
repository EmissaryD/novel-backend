use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use jsonwebtoken::errors::ErrorKind;
use serde_json::json;
use thiserror::Error;
use validator::ValidationErrors;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error(transparent)]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error(transparent)]
    Jwt(#[from] jsonwebtoken::errors::Error),
    #[error(transparent)]
    Session(#[from] tower_sessions::session::Error),
    #[error("{0}")]
    Internal(String),
}

impl AppError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::BadRequest(message.into())
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::Unauthorized(message.into())
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden(message.into())
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict(message.into())
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }

    pub fn validation(errors: ValidationErrors) -> Self {
        let details = errors
            .field_errors()
            .iter()
            .map(|(field, errs)| {
                let messages = errs
                    .iter()
                    .map(|err| {
                        err.message
                            .as_ref()
                            .map(ToString::to_string)
                            .unwrap_or_else(|| err.code.to_string())
                    })
                    .collect::<Vec<_>>()
                    .join("、");
                format!("{field}: {messages}")
            })
            .collect::<Vec<_>>()
            .join("; ");

        Self::Validation(details)
    }

    /// 从 SQLx 错误转换为友好的应用错误
    fn from_sqlx_error(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::Database(db_err) => {
                let constraint = db_err.constraint();
                let message = db_err.message();

                // 唯一约束冲突
                if db_err.is_unique_violation() {
                    let user_msg = match constraint {
                        Some(c) => Self::format_unique_constraint_message(c, message),
                        None => "数据已存在，无法重复添加".to_string(),
                    };
                    Self::Conflict(user_msg)
                }
                // 外键约束冲突
                else if db_err.is_foreign_key_violation() {
                    let user_msg = match constraint {
                        Some(c) => {
                            format!("关联的数据不存在: {}", Self::humanize_constraint_name(c))
                        }
                        None => "关联的数据不存在".to_string(),
                    };
                    Self::BadRequest(user_msg)
                }
                // 其他数据库错误
                else {
                    tracing::error!(error = %message, constraint = ?constraint, "database error");
                    Self::Internal("数据库操作失败".to_string())
                }
            }
            sqlx::Error::RowNotFound => Self::NotFound("数据不存在".to_string()),
            _ => {
                tracing::error!(error = %err, "sqlx error");
                Self::Internal("数据库操作失败".to_string())
            }
        }
    }

    /// 格式化唯一约束冲突的用户友好消息
    fn format_unique_constraint_message(constraint: &str, _message: &str) -> String {
        // PostgreSQL 约束名格式通常是 table_column_key 或 table_columns_key
        let constraint_lower = constraint.to_lowercase();

        // 常见约束的友好消息映射
        match constraint_lower.as_str() {
            // 用户相关
            "users_email_key" => "该邮箱已被注册",
            "users_pkey" => "用户ID已存在",

            // 小说相关
            "novels_pkey" => "小说ID已存在",

            // 大纲相关
            "outlines_novel_id_chapter_index_key" => "该章节序号的大纲已存在，请使用其他序号",

            // 章节相关
            "chapters_novel_id_chapter_index_key" => "该章节序号已存在，请使用其他序号",
            "chapters_pkey" => "章节ID已存在",

            // 角色相关
            "characters_novel_id_name_key" | "idx_characters_novel_name_unique" => {
                "该角色名称已存在"
            }
            "characters_pkey" => "角色ID已存在",

            // 势力相关
            "forces_novel_id_name_key" => "该势力名称已存在",
            "forces_pkey" => "势力ID已存在",

            // 道具相关
            "items_novel_id_name_key" | "idx_items_novel_name_unique" => "该道具名称已存在",
            "items_pkey" => "道具ID已存在",

            // 地点相关
            "locations_novel_id_name_key" | "idx_locations_novel_name_unique" => "该地点名称已存在",
            "locations_pkey" => "地点ID已存在",

            // 世界观设定相关
            "world_settings_novel_id_category_name_key" => "该类别的设定项名称已存在",
            "world_settings_pkey" => "世界观设定ID已存在",

            // 伏笔相关
            "foreshadowings_pkey" => "伏笔ID已存在",

            // 剧情点相关
            "plot_points_pkey" => "剧情点ID已存在",

            // 章节版本相关
            "chapter_versions_chapter_id_version_key" => "该章节版本已存在",

            // 角色关系相关
            "character_relationships_pkey" => "角色关系ID已存在",

            // 生成日志相关
            "generation_logs_pkey" => "生成日志ID已存在",

            // 默认处理
            _ => {
                // 尝试从约束名中提取字段名
                "数据已存在，无法重复添加"
            }
        }
        .to_string()
    }

    /// 将字段名转换为中文
    fn humanize_field_name(field: &str) -> String {
        match field {
            "email" => "邮箱",
            "username" => "用户名",
            "name" => "名称",
            "title" => "标题",
            "chapter" => "章节",
            "novel" => "小说",
            "character" => "角色",
            "force" => "势力",
            "item" => "道具",
            "location" => "地点",
            "category" => "分类",
            "index" => "序号",
            _ => field,
        }
        .to_string()
    }

    /// 将约束名转换为可读格式
    fn humanize_constraint_name(constraint: &str) -> String {
        let constraint_lower = constraint.to_lowercase();
        let parts: Vec<&str> = constraint_lower.split('_').collect();

        // 过滤掉常见的后缀
        parts
            .iter()
            .filter(|p| !["key", "idx", "uq", "pk", "fk", "id"].contains(p))
            .map(|p| Self::humanize_field_name(p))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) | Self::Validation(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) | Self::Jwt(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Migrate(_) | Self::Session(_) | Self::Internal(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }

    fn client_message(&self) -> String {
        match self {
            Self::Jwt(err) => match err.kind() {
                ErrorKind::ExpiredSignature => "登录态已过期，请重新刷新令牌".to_string(),
                _ => "无效的访问令牌".to_string(),
            },
            Self::Migrate(_) | Self::Session(_) | Self::Internal(_) => "服务器内部错误".to_string(),
            _ => self.to_string(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status_code();

        if status.is_server_error() {
            tracing::error!(error = %self, "request failed");
        } else {
            tracing::warn!(error = %self, "request rejected");
        }

        let body = Json(json!({
            "code": status.as_u16(),
            "message": self.client_message(),
            "data": serde_json::Value::Null,
        }));

        (status, body).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        Self::from_sqlx_error(err)
    }
}
