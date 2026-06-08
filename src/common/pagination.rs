use serde::{Deserialize, Serialize};

/// 分页查询参数
#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    /// 页码，从 1 开始，默认 1
    #[serde(default = "default_page")]
    pub page: u32,
    /// 每页数量，默认 20，最大 100
    #[serde(default = "default_per_page")]
    pub per_page: u32,
}

fn default_page() -> u32 {
    1
}

fn default_per_page() -> u32 {
    20
}

impl PaginationQuery {
    pub fn page(&self) -> u32 {
        self.page.max(1)
    }

    pub fn offset(&self) -> u32 {
        self.page().saturating_sub(1) * self.limit()
    }

    pub fn limit(&self) -> u32 {
        self.per_page.clamp(1, 100)
    }
}

/// 分页响应包装
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationInfo,
}

#[derive(Debug, Serialize)]
pub struct PaginationInfo {
    pub page: u32,
    pub per_page: u32,
    pub total: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, page: u32, per_page: u32, total: u32) -> Self {
        let page = page.max(1);
        let per_page = per_page.clamp(1, 100);
        let total_pages = if per_page > 0 {
            (total + per_page - 1) / per_page
        } else {
            0
        };
        Self {
            data,
            pagination: PaginationInfo {
                page,
                per_page,
                total,
                total_pages,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_uses_capped_limit() {
        let query = PaginationQuery {
            page: 2,
            per_page: 1000,
        };

        assert_eq!(query.limit(), 100);
        assert_eq!(query.offset(), 100);
    }

    #[test]
    fn response_reports_effective_pagination_values() {
        let response = PaginatedResponse::<()>::new(Vec::new(), 0, 1000, 250);

        assert_eq!(response.pagination.page, 1);
        assert_eq!(response.pagination.per_page, 100);
        assert_eq!(response.pagination.total_pages, 3);
    }
}
