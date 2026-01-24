pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysApi;

/// 系统API Repository trait
#[async_trait]
pub trait SysApiRepository: Send + Sync {
    async fn save(&self, api: SysApi) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysApi>>;
    async fn find_by_code(&self, code: &str) -> Result<Option<SysApi>>;
    async fn find_by_path_and_method(&self, path: &str, method: &str) -> Result<Vec<SysApi>>;
    async fn find_codes_by_ids(&self, api_ids: Vec<i64>) -> Result<Vec<String>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysApi>>;
    async fn find_all(&self) -> Result<Vec<SysApi>>;
    async fn soft_delete(&self, id: i64) -> Result<()>;
    async fn physical_delete(&self, id: i64) -> Result<()>;
    async fn batch_soft_delete(&self, ids: Vec<i64>) -> Result<usize>;
    async fn batch_physical_delete(&self, ids: Vec<i64>) -> Result<usize>;
}

pub use repository::DieselSysApiRepository;
