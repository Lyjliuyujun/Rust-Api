//! 系统角色路由模块

pub mod handlers;

pub use handlers::routes;
// 导出处理函数供 OpenAPI 使用
pub use handlers::{
    create_role,
    update_role,
    get_role,
    list_roles,
    delete_role,
};
