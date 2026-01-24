#![allow(dead_code)]
#![allow(unused)]

pub mod service;

pub use service::{IBaseService, BaseService};
pub use service::sys_user::{SysUserService, CreateSysUserCommand, UpdateSysUserCommand};
pub use service::sys_role::{SysRoleService, CreateSysRoleCommand, UpdateSysRoleCommand};