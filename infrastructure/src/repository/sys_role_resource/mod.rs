pub mod repository;

use async_trait::async_trait;
use shared::Result;

/// 角色资源关联Repository trait
#[async_trait]
pub trait SysRoleResourceRepository: Send + Sync {
    async fn find_resource_ids_by_role_ids(&self, role_ids: Vec<i64>) -> Result<Vec<i64>>;
}

pub use repository::DieselSysRoleResourceRepository;
