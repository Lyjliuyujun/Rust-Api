use utoipa::OpenApi;
use application::{CreateSysUserCommand, UpdateSysUserCommand, CreateSysRoleCommand, UpdateSysRoleCommand};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::routes::sys_user::handlers::create_user,
        crate::routes::sys_user::handlers::update_user,
        crate::routes::sys_user::handlers::get_user,
        crate::routes::sys_user::handlers::list_users,
        crate::routes::sys_user::handlers::delete_user,
        crate::routes::sys_role::handlers::create_role,
        crate::routes::sys_role::handlers::update_role,
        crate::routes::sys_role::handlers::get_role,
        crate::routes::sys_role::handlers::list_roles,
        crate::routes::sys_role::handlers::delete_role,
    ),
    components(schemas(
        CreateSysUserCommand,
        UpdateSysUserCommand,
        CreateSysRoleCommand,
        UpdateSysRoleCommand,
    )),
    tags(
        (name = "sys-users", description = "系统用户管理相关接口"),
        (name = "sys-roles", description = "系统角色管理相关接口"),
    ),
)]
pub struct ApiDoc;

// utoipa 5.4.0 使用 openapi() 关联函数
impl ApiDoc {
    pub fn openapi() -> utoipa::openapi::OpenApi {
        <ApiDoc as utoipa::OpenApi>::openapi()
    }
}

