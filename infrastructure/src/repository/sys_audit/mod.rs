pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysAudit;

/// 审计日志Repository trait
/// 
/// 注意：审计日志基于 BaseEntityCreate + IBaseTenant，不可更新，只能创建和查询
#[async_trait]
pub trait SysAuditRepository: Send + Sync {
    async fn save(&self, audit: SysAudit) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysAudit>>;
    async fn find_by_entity_type(&self, entity_type: &str, tenant_id: Option<i64>) -> Result<Vec<SysAudit>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysAudit>>;
}

pub use repository::DieselSysAuditRepository;
