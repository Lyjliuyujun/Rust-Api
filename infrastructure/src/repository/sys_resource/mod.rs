pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysResource;

/// 系统资源Repository trait
#[async_trait]
pub trait SysResourceRepository: Send + Sync {
    async fn save(&self, resource: SysResource) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysResource>>;
    async fn find_by_code(&self, code: &str) -> Result<Option<SysResource>>;
    async fn find_by_parent_id(&self, parent_id: Option<i64>) -> Result<Vec<SysResource>>;
    async fn find_by_resource_type(&self, resource_type: i32) -> Result<Vec<SysResource>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysResource>>;
    async fn find_all(&self) -> Result<Vec<SysResource>>;
    async fn soft_delete(&self, id: i64) -> Result<()>;
    async fn physical_delete(&self, id: i64) -> Result<()>;
    async fn batch_soft_delete(&self, ids: Vec<i64>) -> Result<usize>;
    async fn batch_physical_delete(&self, ids: Vec<i64>) -> Result<usize>;
}

pub use repository::DieselSysResourceRepository;
