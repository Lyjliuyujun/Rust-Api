pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysUser;

/// 系统用户Repository trait
#[async_trait]
pub trait SysUserRepository: Send + Sync {
    async fn save(&self, user: SysUser) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysUser>>;
    async fn find_by_username(&self, username: &str) -> Result<Option<SysUser>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysUser>>;
    async fn find_all(&self) -> Result<Vec<SysUser>>;
    async fn soft_delete(&self, id: i64) -> Result<()>;
    async fn physical_delete(&self, id: i64) -> Result<()>;
    async fn batch_soft_delete(&self, ids: Vec<i64>) -> Result<usize>;
    async fn batch_physical_delete(&self, ids: Vec<i64>) -> Result<usize>;
}

pub use repository::DieselSysUserRepository;
