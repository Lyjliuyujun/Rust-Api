pub mod repository;

use async_trait::async_trait;
use shared::Result;

/// 资源API关联Repository trait
#[async_trait]
pub trait SysResourceApiRelationRepository: Send + Sync {
    async fn find_api_ids_by_resource_ids(&self, resource_ids: Vec<i64>) -> Result<Vec<i64>>;
}

pub use repository::DieselSysResourceApiRelationRepository;
