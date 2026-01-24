//! 系统角色路由模块

pub mod handlers;

pub use handlers::routes;
// 导出处理函数供 OpenAPI 使用
pub use handlers::{
    create_role,
    update_role,
    get_role,
    list_roles,
    list_all_roles,
    delete_role,
    physical_delete_role,
    batch_delete_roles,
};
