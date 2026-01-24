#![allow(dead_code)]
#![allow(unused)]

pub mod config;
pub mod logging;
pub mod database;
pub mod cache;
pub mod crypto;
pub mod http_client;
pub mod schema;
pub mod models;
pub mod repository;
pub mod auth;
pub mod upload;

pub use config::{AppConfig, load_config};
pub use logging::init_logging;
pub use database::{DatabasePool, get_database_pool, init_database_pool, PgPool};
pub use cache::{CacheService, get_cache_service, init_cache_service};
pub use shared::CacheService as CacheServiceTrait;
pub use crypto::{Argon2PasswordService, PasswordService};
pub use auth::{JwtService, IApiPermissionService};
pub use upload::{IUploadTool, UploadTool, FileInfo, FileSize};
pub use models::{
    SysUser, SysRole, SysOrg, SysResource, SysApi,
    SysRoleUser, SysRoleResource, SysResourceApiRelation, SysRoleDataScope,
    SysDictionaryHeader, SysDictionaryEntry,
    SysAttachment, SysLoginLog, SysAudit,
    UserStatus, UserType, OrgType, ResourceType, ResourceIconType, ApiMatchMode, DataScopeType
};
pub use repository::{
    //impl
    DieselSysUserRepository,
    DieselSysRoleRepository,
    DieselSysOrgRepository,
    DieselSysResourceRepository,
    DieselSysApiRepository,
    DieselSysRoleUserRepository,
    DieselSysRoleResourceRepository,
    DieselSysResourceApiRelationRepository,
    DieselSysDictionaryHeaderRepository,
    DieselSysDictionaryEntryRepository,
    DieselSysAttachmentRepository,
    DieselSysLoginLogRepository,
    DieselSysAuditRepository,

    // trait
    SysUserRepository,
    SysRoleRepository,
    SysOrgRepository,
    SysResourceRepository,
    SysApiRepository,
    SysRoleUserRepository,
    SysRoleResourceRepository,
    SysResourceApiRelationRepository,
    SysDictionaryHeaderRepository,
    SysDictionaryEntryRepository,
    SysAttachmentRepository,
    SysLoginLogRepository,
    SysAuditRepository,
};
