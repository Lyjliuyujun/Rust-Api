use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 用户ID
pub type UserId = Uuid;

/// 订单ID
pub type OrderId = Uuid;

/// 分页参数
#[derive(Debug, Deserialize, Serialize)]
pub struct Pagination {
    pub page: u32,
    pub page_size: u32,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

/// 分页响应
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
}
