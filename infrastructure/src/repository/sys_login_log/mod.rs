pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysLoginLog;

/// 登录日志Repository trait
/// 
/// 注意：登录日志基于 BaseEntityCreate，不可更新，只能创建和查询
#[async_trait]
pub trait SysLoginLogRepository: Send + Sync {
    async fn save(&self, log: SysLoginLog) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysLoginLog>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysLoginLog>>;
}

pub use repository::DieselSysLoginLogRepository;
