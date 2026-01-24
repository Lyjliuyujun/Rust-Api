pub mod repository;

use async_trait::async_trait;
use shared::Result;
use crate::models::SysRoleUser;

/// 角色用户关联Repository trait
#[async_trait]
pub trait SysRoleUserRepository: Send + Sync {
    async fn find_role_ids_by_user_id(&self, user_id: i64) -> Result<Vec<i64>>;
    async fn save(&self, role_user: SysRoleUser) -> Result<()>;
    async fn delete_by_user_id_and_role_id(&self, user_id: i64, role_id: i64) -> Result<()>;
}

pub use repository::DieselSysRoleUserRepository;
