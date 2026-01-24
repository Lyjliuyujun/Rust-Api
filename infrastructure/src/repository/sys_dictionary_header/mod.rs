pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysDictionaryHeader;

/// 数据字典分类Repository trait
#[async_trait]
pub trait SysDictionaryHeaderRepository: Send + Sync {
    async fn save(&self, header: SysDictionaryHeader) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysDictionaryHeader>>;
    async fn find_by_code(&self, code: &str) -> Result<Option<SysDictionaryHeader>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysDictionaryHeader>>;
    async fn find_all(&self) -> Result<Vec<SysDictionaryHeader>>;
    async fn soft_delete(&self, id: i64) -> Result<()>;
    async fn physical_delete(&self, id: i64) -> Result<()>;
    async fn batch_soft_delete(&self, ids: Vec<i64>) -> Result<usize>;
    async fn batch_physical_delete(&self, ids: Vec<i64>) -> Result<usize>;
}

pub use repository::DieselSysDictionaryHeaderRepository;
