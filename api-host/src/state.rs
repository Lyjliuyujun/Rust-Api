//! 应用状态管理
//! 
//! 定义应用状态（AppState），用于在路由处理器中注入服务实例，
//! 避免每个请求都重复创建服务，提升性能。

use std::sync::Arc;
use application::{
    SysUserService, SysRoleService, SysOrgService, SysResourceService, SysApiService, 
    AuthService, ApiPermissionService,
    SysDictionaryHeaderService, SysDictionaryEntryService,
    SysAttachmentService, SysLoginLogService, SysAuditService,
};
use infrastructure::{
    Argon2PasswordService, 
    DieselSysUserRepository, DieselSysRoleRepository, DieselSysOrgRepository, 
    DieselSysResourceRepository, DieselSysApiRepository,
    DieselSysRoleUserRepository, DieselSysRoleResourceRepository, DieselSysResourceApiRelationRepository,
    DieselSysDictionaryHeaderRepository, DieselSysDictionaryEntryRepository,
    DieselSysAttachmentRepository, DieselSysLoginLogRepository, DieselSysAuditRepository,
    get_database_pool, 
    SysUserRepository, SysOrgRepository, SysResourceRepository, SysApiRepository,
    SysRoleUserRepository, SysRoleResourceRepository, SysResourceApiRelationRepository,
    SysDictionaryHeaderRepository, SysDictionaryEntryRepository,
    SysAttachmentRepository, SysLoginLogRepository, SysAuditRepository,
    JwtService, load_config
};

/// 应用状态
/// 
/// 包含所有业务服务的实例，通过 State 注入到路由处理器中
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<SysUserService>,
    pub role_service: Arc<SysRoleService>,
    pub org_service: Arc<SysOrgService>,
    pub resource_service: Arc<SysResourceService>,
    pub api_service: Arc<SysApiService>,
    pub auth_service: Arc<AuthService>,
    pub api_permission_service: Arc<ApiPermissionService>,
    pub jwt_service: Arc<JwtService>,
    pub dictionary_header_service: Arc<SysDictionaryHeaderService>,
    pub dictionary_entry_service: Arc<SysDictionaryEntryService>,
    pub attachment_service: Arc<SysAttachmentService>,
    pub login_log_service: Arc<SysLoginLogService>,
    pub audit_service: Arc<SysAuditService>,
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
        let user_service = Arc::new(SysUserService::new(user_repo.clone(), password_service.clone()));
        
        // 创建角色服务
        let role_repo = Arc::new(DieselSysRoleRepository::new(pool.clone()));
        let role_service = Arc::new(SysRoleService::new(role_repo));
        
        // 创建组织服务
        let org_repo: Arc<dyn SysOrgRepository> = Arc::new(DieselSysOrgRepository::new(pool.clone()));
        let org_service = Arc::new(SysOrgService::new(org_repo));
        
        // 创建资源服务
        let resource_repo: Arc<dyn SysResourceRepository> = Arc::new(DieselSysResourceRepository::new(pool.clone()));
        let resource_service = Arc::new(SysResourceService::new(resource_repo));
        
        // 创建API服务
        let api_repo: Arc<dyn SysApiRepository> = Arc::new(DieselSysApiRepository::new(pool.clone()));
        let api_service = Arc::new(SysApiService::new(api_repo.clone()));
        
        // 创建 JWT 服务
        let config = load_config()
            .map_err(|e| {
                eprintln!("加载配置失败: {}", e);
                std::process::exit(1);
            })
            .unwrap();
        let jwt_service = Arc::new(
            JwtService::new(config.jsonwebtoken.clone())
                .map_err(|e| {
                    eprintln!("创建 JWT 服务失败: {}", e);
                    std::process::exit(1);
                })
                .unwrap()
        );
        
        // 创建认证服务
        let auth_service = Arc::new(AuthService::new(
            user_repo.clone(),
            password_service.clone(),
            jwt_service.clone(),
        ));
        
        // 创建关联实体的 Repository
        let role_user_repo: Arc<dyn SysRoleUserRepository> = Arc::new(DieselSysRoleUserRepository::new(pool.clone()));
        let role_resource_repo: Arc<dyn SysRoleResourceRepository> = Arc::new(DieselSysRoleResourceRepository::new(pool.clone()));
        let resource_api_relation_repo: Arc<dyn SysResourceApiRelationRepository> = Arc::new(DieselSysResourceApiRelationRepository::new(pool.clone()));
        
        // 创建 API权限服务
        let api_permission_service = Arc::new(ApiPermissionService::new(
            role_user_repo,
            role_resource_repo,
            resource_api_relation_repo,
            api_repo.clone(),
        ));
        
        // 创建数据字典分类服务
        let dictionary_header_repo: Arc<dyn SysDictionaryHeaderRepository> = Arc::new(DieselSysDictionaryHeaderRepository::new(pool.clone()));
        let dictionary_header_service = Arc::new(SysDictionaryHeaderService::new(dictionary_header_repo));
        
        // 创建数据字典明细服务
        let dictionary_entry_repo: Arc<dyn SysDictionaryEntryRepository> = Arc::new(DieselSysDictionaryEntryRepository::new(pool.clone()));
        let dictionary_entry_service = Arc::new(SysDictionaryEntryService::new(dictionary_entry_repo));
        
        // 创建附件服务
        let attachment_repo: Arc<dyn SysAttachmentRepository> = Arc::new(DieselSysAttachmentRepository::new(pool.clone()));
        let attachment_service = Arc::new(SysAttachmentService::new(attachment_repo));
        
        // 创建登录日志服务
        let login_log_repo: Arc<dyn SysLoginLogRepository> = Arc::new(DieselSysLoginLogRepository::new(pool.clone()));
        let login_log_service = Arc::new(SysLoginLogService::new(login_log_repo));
        
        // 创建审计日志服务
        let audit_repo: Arc<dyn SysAuditRepository> = Arc::new(DieselSysAuditRepository::new(pool.clone()));
        let audit_service = Arc::new(SysAuditService::new(audit_repo));
        
        Self {
            user_service,
            role_service,
            org_service,
            resource_service,
            api_service,
            auth_service,
            api_permission_service,
            jwt_service,
            dictionary_header_service,
            dictionary_entry_service,
            attachment_service,
            login_log_service,
            audit_service,
        }
    }
}
