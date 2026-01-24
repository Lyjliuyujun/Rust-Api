//! 系统用户路由模块

pub mod handlers;

pub use handlers::routes;
// 导出处理函数供 OpenAPI 使用
pub use handlers::{
    create_user,
    update_user,
    get_user,
    list_users,
    delete_user,
};
