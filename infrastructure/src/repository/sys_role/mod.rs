pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysRole;

/// 系统角色Repository trait
#[async_trait]
pub trait SysRoleRepository: Send + Sync {
    async fn save(&self, role: SysRole) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysRole>>;
    async fn find_by_code(&self, code: &str) -> Result<Option<SysRole>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysRole>>;
    async fn find_all(&self) -> Result<Vec<SysRole>>;
    async fn soft_delete(&self, id: i64) -> Result<()>;
    async fn physical_delete(&self, id: i64) -> Result<()>;
    async fn batch_soft_delete(&self, ids: Vec<i64>) -> Result<usize>;
    async fn batch_physical_delete(&self, ids: Vec<i64>) -> Result<usize>;
}

pub use repository::DieselSysRoleRepository;
