pub mod repository;

use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysAttachment;

/// 附件Repository trait
#[async_trait]
pub trait SysAttachmentRepository: Send + Sync {
    async fn save(&self, attachment: SysAttachment) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysAttachment>>;
    async fn find_by_tag(&self, tag: &str) -> Result<Vec<SysAttachment>>;
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysAttachment>>;
    async fn find_all(&self) -> Result<Vec<SysAttachment>>;
    async fn soft_delete(&self, id: i64) -> Result<()>;
    async fn physical_delete(&self, id: i64) -> Result<()>;
    async fn batch_soft_delete(&self, ids: Vec<i64>) -> Result<usize>;
    async fn batch_physical_delete(&self, ids: Vec<i64>) -> Result<usize>;
}

pub use repository::DieselSysAttachmentRepository;
