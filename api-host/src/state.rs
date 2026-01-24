//! 应用状态管理
//! 
//! 定义应用状态（AppState），用于在路由处理器中注入服务实例，
//! 避免每个请求都重复创建服务，提升性能。

use std::sync::Arc;
use application::{SysUserService, SysRoleService};
use infrastructure::{Argon2PasswordService, DieselSysUserRepository, DieselSysRoleRepository, get_database_pool, SysUserRepository};

/// 应用状态
/// 
/// 包含所有业务服务的实例，通过 State 注入到路由处理器中
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<SysUserService>,
    pub role_service: Arc<SysRoleService>,
}

impl AppState {
    /// 创建应用状态
    /// 
    /// 初始化所有服务实例，包括 Repository 和 Service
    pub fn new() -> Self {
        let pool = get_database_pool();
        
        // 创建用户服务
        let user_repo: Arc<dyn SysUserRepository> = Arc::new(DieselSysUserRepository::new(pool.clone()));
        let password_service = Arc::new(Argon2PasswordService::new());
        let user_service = Arc::new(SysUserService::new(user_repo, password_service));
        
        // 创建角色服务
        let role_repo = Arc::new(DieselSysRoleRepository::new(pool.clone()));
        let role_service = Arc::new(SysRoleService::new(role_repo));
        
        Self {
            user_service,
            role_service,
        }
    }
}
