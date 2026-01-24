pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysDictionaryEntry;

/// 数据字典明细Repository trait
#[async_trait]
pub trait SysDictionaryEntryRepository: Send + Sync {
    async fn save(&self, entry: SysDictionaryEntry) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysDictionaryEntry>>;
    async fn find_by_header_id(&self, header_id: i64) -> Result<Vec<SysDictionaryEntry>>;
    async fn find_by_parent_id(&self, parent_id: Option<i64>) -> Result<Vec<SysDictionaryEntry>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysDictionaryEntry>>;
    async fn find_all(&self) -> Result<Vec<SysDictionaryEntry>>;
    async fn soft_delete(&self, id: i64) -> Result<()>;
    async fn physical_delete(&self, id: i64) -> Result<()>;
    async fn batch_soft_delete(&self, ids: Vec<i64>) -> Result<usize>;
    async fn batch_physical_delete(&self, ids: Vec<i64>) -> Result<usize>;
}

pub use repository::DieselSysDictionaryEntryRepository;
