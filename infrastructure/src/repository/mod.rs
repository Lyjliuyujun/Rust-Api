pub mod base_repository;
pub mod sys_user;
pub mod sys_role;

// 导出 BaseRepository 工具函数，供其他 Repository 使用
pub use base_repository::{map_db_error, get_write_conn, get_read_conn, PgConn};
pub use sys_user::{DieselSysUserRepository, SysUserRepository};
pub use sys_role::DieselSysRoleRepository;
