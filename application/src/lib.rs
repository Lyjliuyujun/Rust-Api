#![allow(dead_code)]
#![allow(unused)]

pub mod service;

pub use service::{IBaseService, BaseService};
pub use service::sys_user::{SysUserService, CreateSysUserCommand, UpdateSysUserCommand};
pub use service::sys_role::{SysRoleService, CreateSysRoleCommand, UpdateSysRoleCommand};
pub use service::sys_org::{SysOrgService, CreateSysOrgCommand, UpdateSysOrgCommand};
pub use service::sys_resource::{SysResourceService, CreateSysResourceCommand, UpdateSysResourceCommand};
pub use service::sys_api::{SysApiService, CreateSysApiCommand, UpdateSysApiCommand, ApiPermissionService};
pub use service::auth::{AuthService, LoginRequest, LoginResponse, RefreshTokenRequest, RefreshTokenResponse, UserInfoResponse};
pub use service::sys_dictionary::{
    SysDictionaryHeaderService, CreateSysDictionaryHeaderCommand, UpdateSysDictionaryHeaderCommand,
    SysDictionaryEntryService, CreateSysDictionaryEntryCommand, UpdateSysDictionaryEntryCommand,
};
pub use service::sys_attachment::{SysAttachmentService, CreateSysAttachmentCommand, UpdateSysAttachmentCommand};
pub use service::sys_login_log::{SysLoginLogService, CreateSysLoginLogCommand};
pub use service::sys_audit::{SysAuditService, CreateSysAuditCommand};