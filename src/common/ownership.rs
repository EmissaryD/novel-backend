use sqlx::PgPool;

use super::error::AppResult;

#[derive(Debug, Clone, Copy)]
pub enum NovelScopedTable {
    Chapters,
    Characters,
    Forces,
    Items,
    Locations,
    Outlines,
}

impl NovelScopedTable {
    fn exists_query(self) -> &'static str {
        match self {
            Self::Chapters => {
                "SELECT EXISTS(SELECT 1 FROM chapters WHERE id = $1 AND novel_id = $2)"
            }
            Self::Characters => {
                "SELECT EXISTS(SELECT 1 FROM characters WHERE id = $1 AND novel_id = $2)"
            }
            Self::Forces => "SELECT EXISTS(SELECT 1 FROM forces WHERE id = $1 AND novel_id = $2)",
            Self::Items => "SELECT EXISTS(SELECT 1 FROM items WHERE id = $1 AND novel_id = $2)",
            Self::Locations => {
                "SELECT EXISTS(SELECT 1 FROM locations WHERE id = $1 AND novel_id = $2)"
            }
            Self::Outlines => {
                "SELECT EXISTS(SELECT 1 FROM outlines WHERE id = $1 AND novel_id = $2)"
            }
        }
    }
}

pub async fn row_belongs_to_novel(
    db: &PgPool,
    table: NovelScopedTable,
    id: i32,
    novel_id: i32,
) -> AppResult<bool> {
    sqlx::query_scalar::<_, bool>(table.exists_query())
        .bind(id)
        .bind(novel_id)
        .fetch_one(db)
        .await
        .map_err(Into::into)
}
