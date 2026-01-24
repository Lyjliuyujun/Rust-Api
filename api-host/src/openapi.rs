use utoipa::OpenApi;
use application::{
    // SysUser
    CreateSysUserCommand, UpdateSysUserCommand,
    // SysRole
    CreateSysRoleCommand, UpdateSysRoleCommand,
    // SysOrg
    CreateSysOrgCommand, UpdateSysOrgCommand,
    // SysResource
    CreateSysResourceCommand, UpdateSysResourceCommand,
    // SysApi
    CreateSysApiCommand, UpdateSysApiCommand,
    // SysDictionary
    CreateSysDictionaryHeaderCommand, UpdateSysDictionaryHeaderCommand,
    CreateSysDictionaryEntryCommand, UpdateSysDictionaryEntryCommand,
    // SysAttachment
    CreateSysAttachmentCommand, UpdateSysAttachmentCommand,
    // SysLoginLog
    CreateSysLoginLogCommand,
    // SysAudit
    CreateSysAuditCommand,
};
use shared::{
    InputPage, InputFilter, OutputEntity, OutputPage, OutputFormat,
    BatchInput, BatchDeleteInput,
    OutputEntityValue, OutputPageValue, OutputFormatValue,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        // Auth
        crate::routes::auth::handlers::login,
        crate::routes::auth::handlers::refresh_token,
        crate::routes::auth::handlers::get_user_info,
        
        // SysUser
        crate::routes::sys_user::handlers::create_user,
        crate::routes::sys_user::handlers::update_user,
        crate::routes::sys_user::handlers::get_user,
        crate::routes::sys_user::handlers::list_users,
        crate::routes::sys_user::handlers::list_all_users,
        crate::routes::sys_user::handlers::delete_user,
        crate::routes::sys_user::handlers::physical_delete_user,
        crate::routes::sys_user::handlers::batch_delete_users,
        
        // SysRole
        crate::routes::sys_role::handlers::create_role,
        crate::routes::sys_role::handlers::update_role,
        crate::routes::sys_role::handlers::get_role,
        crate::routes::sys_role::handlers::list_roles,
        crate::routes::sys_role::handlers::list_all_roles,
        crate::routes::sys_role::handlers::delete_role,
        crate::routes::sys_role::handlers::physical_delete_role,
        crate::routes::sys_role::handlers::batch_delete_roles,
        
        // SysOrg
        crate::routes::sys_org::handlers::create_org,
        crate::routes::sys_org::handlers::update_org,
        crate::routes::sys_org::handlers::get_org,
        crate::routes::sys_org::handlers::list_orgs,
        crate::routes::sys_org::handlers::list_all_orgs,
        crate::routes::sys_org::handlers::get_orgs_by_parent,
        crate::routes::sys_org::handlers::get_orgs_by_parent_root,
        crate::routes::sys_org::handlers::delete_org,
        crate::routes::sys_org::handlers::physical_delete_org,
        crate::routes::sys_org::handlers::batch_delete_orgs,
        
        // SysResource
        crate::routes::sys_resource::handlers::create_resource,
        crate::routes::sys_resource::handlers::update_resource,
        crate::routes::sys_resource::handlers::get_resource,
        crate::routes::sys_resource::handlers::list_resources,
        crate::routes::sys_resource::handlers::list_all_resources,
        crate::routes::sys_resource::handlers::get_resources_by_parent,
        crate::routes::sys_resource::handlers::get_resources_by_parent_root,
        crate::routes::sys_resource::handlers::get_resources_by_type,
        crate::routes::sys_resource::handlers::delete_resource,
        crate::routes::sys_resource::handlers::physical_delete_resource,
        crate::routes::sys_resource::handlers::batch_delete_resources,
        
        // SysApi
        crate::routes::sys_api::handlers::create_api,
        crate::routes::sys_api::handlers::update_api,
        crate::routes::sys_api::handlers::get_api,
        crate::routes::sys_api::handlers::list_apis,
        crate::routes::sys_api::handlers::list_all_apis,
        crate::routes::sys_api::handlers::delete_api,
        crate::routes::sys_api::handlers::physical_delete_api,
        crate::routes::sys_api::handlers::batch_delete_apis,
        
        // SysDictionary
        crate::routes::sys_dictionary::handlers::create_header,
        crate::routes::sys_dictionary::handlers::update_header,
        crate::routes::sys_dictionary::handlers::get_header,
        crate::routes::sys_dictionary::handlers::get_header_by_code,
        crate::routes::sys_dictionary::handlers::list_all_headers,
        crate::routes::sys_dictionary::handlers::delete_header,
        crate::routes::sys_dictionary::handlers::physical_delete_header,
        crate::routes::sys_dictionary::handlers::batch_delete_headers,
        crate::routes::sys_dictionary::handlers::create_entry,
        crate::routes::sys_dictionary::handlers::update_entry,
        crate::routes::sys_dictionary::handlers::get_entry,
        crate::routes::sys_dictionary::handlers::get_entries_by_header_id,
        crate::routes::sys_dictionary::handlers::list_all_entries,
        crate::routes::sys_dictionary::handlers::delete_entry,
        crate::routes::sys_dictionary::handlers::physical_delete_entry,
        crate::routes::sys_dictionary::handlers::batch_delete_entries,
        
        // SysAttachment
        crate::routes::sys_attachment::handlers::create_attachment,
        crate::routes::sys_attachment::handlers::update_attachment,
        crate::routes::sys_attachment::handlers::get_attachment,
        crate::routes::sys_attachment::handlers::get_attachments_by_tag,
        crate::routes::sys_attachment::handlers::list_all_attachments,
        crate::routes::sys_attachment::handlers::delete_attachment,
        crate::routes::sys_attachment::handlers::physical_delete_attachment,
        crate::routes::sys_attachment::handlers::batch_delete_attachments,
        
        // SysLoginLog
        crate::routes::sys_login_log::handlers::create_login_log,
        crate::routes::sys_login_log::handlers::get_login_log,
        
        // SysAudit
        crate::routes::sys_audit::handlers::create_audit,
        crate::routes::sys_audit::handlers::get_audit,
        crate::routes::sys_audit::handlers::get_audits_by_entity_type,
        
        // Upload
        crate::routes::upload::handlers::upload_avatar,
        crate::routes::upload::handlers::upload_file,
    ),
    components(schemas(
        // Common DTOs
        InputPage,
        InputFilter,
        OutputEntityValue,
        OutputPageValue,
        OutputFormatValue,
        BatchInput,
        BatchDeleteInput,
        
        // SysUser
        CreateSysUserCommand,
        UpdateSysUserCommand,
        
        // SysRole
        CreateSysRoleCommand,
        UpdateSysRoleCommand,
        
        // SysOrg
        CreateSysOrgCommand,
        UpdateSysOrgCommand,
        
        // SysResource
        CreateSysResourceCommand,
        UpdateSysResourceCommand,
        
        // SysApi
        CreateSysApiCommand,
        UpdateSysApiCommand,
        
        // SysDictionary
        CreateSysDictionaryHeaderCommand,
        UpdateSysDictionaryHeaderCommand,
        CreateSysDictionaryEntryCommand,
        UpdateSysDictionaryEntryCommand,
        
        // SysAttachment
        CreateSysAttachmentCommand,
        UpdateSysAttachmentCommand,
        
        // SysLoginLog
        CreateSysLoginLogCommand,
        
        // SysAudit
        CreateSysAuditCommand,
    )),
    tags(
        (name = "auth", description = "认证相关接口"),
        (name = "sys-users", description = "系统用户管理相关接口"),
        (name = "sys-roles", description = "系统角色管理相关接口"),
        (name = "sys-orgs", description = "系统组织管理相关接口"),
        (name = "sys-resources", description = "系统资源管理相关接口"),
        (name = "sys-apis", description = "系统API管理相关接口"),
        (name = "sys-dictionary", description = "数据字典管理相关接口"),
        (name = "sys-attachment", description = "附件管理相关接口"),
        (name = "sys-login-log", description = "登录日志相关接口"),
        (name = "sys-audit", description = "审计日志相关接口"),
        (name = "upload", description = "文件上传相关接口"),
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;

/// 添加 Bearer Token 安全定义
struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::HttpBuilder::new()
                        .scheme(utoipa::openapi::security::HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            )
        }
    }
}

// utoipa 5.4.0 使用 openapi() 关联函数
impl ApiDoc {
    pub fn openapi() -> utoipa::openapi::OpenApi {
        <ApiDoc as utoipa::OpenApi>::openapi()
    }
}
