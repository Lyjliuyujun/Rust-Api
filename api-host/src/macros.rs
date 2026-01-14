//! 路由宏定义
//! 
//! 提供简化 OpenAPI 注解的宏
//! 
//! ## 使用说明
//! 
//! 要了解如何使用这些宏，请查看：
//! - **使用示例文档**：`api-host/src/routes/MACROS_EXAMPLES.md`
//! - **开发指南**：`DEVELOPMENT_GUIDE(开发指导).md` 中的"简化注解（使用宏）"章节
//! 
//! ## 可用的宏
//! 
//! - `api_get!` - 简化 GET 请求的 OpenAPI 注解
//! - `api_post!` - 简化 POST 请求的 OpenAPI 注解
//! - `api_put!` - 简化 PUT 请求的 OpenAPI 注解
//! - `api_delete!` - 简化 DELETE 请求的 OpenAPI 注解

/// 简化 GET 请求的 OpenAPI 注解
/// 
/// # 示例
/// ```rust
/// api_get!(
///     "/api/users/{id}",
///     "users",
///     "获取用户信息",
///     param("id", String, "用户ID")
/// );
/// pub async fn get_user(Path(id): Path<Uuid>) -> Json<ApiResult<User>> {
///     // 实现
/// }
/// ```
#[macro_export]
macro_rules! api_get {
    // 带路径参数的 GET
    (
        $path:literal,
        $tag:literal,
        $desc:literal,
        param($param_name:literal, $param_type:ty, $param_desc:literal)
    ) => {
        #[utoipa::path(
            get,
            path = $path,
            tag = $tag,
            params(
                ($param_name = $param_type, Path, description = $param_desc),
            ),
            responses(
                (status = 200, description = $desc),
                (status = 404, description = "资源不存在"),
            ),
        )]
    };
    
    // 不带路径参数的 GET
    (
        $path:literal,
        $tag:literal,
        $desc:literal
    ) => {
        #[utoipa::path(
            get,
            path = $path,
            tag = $tag,
            responses(
                (status = 200, description = $desc),
            ),
        )]
    };
}

/// 简化 POST 请求的 OpenAPI 注解
/// 
/// # 示例
/// ```rust
/// api_post!(
///     "/api/users",
///     "users",
///     "用户创建信息，包含 username, email, password"
/// );
/// pub async fn create_user(Json(cmd): Json<CreateUserCommand>) -> Json<ApiResult<Uuid>> {
///     // 实现
/// }
/// ```
#[macro_export]
macro_rules! api_post {
    (
        $path:literal,
        $tag:literal,
        $body_desc:literal
    ) => {
        #[utoipa::path(
            post,
            path = $path,
            tag = $tag,
            request_body(
                content_type = "application/json",
                description = $body_desc
            ),
            responses(
                (status = 200, description = "操作成功"),
            ),
        )]
    };
}

/// 简化 PUT 请求的 OpenAPI 注解
#[macro_export]
macro_rules! api_put {
    (
        $path:literal,
        $tag:literal,
        $body_desc:literal,
        param($param_name:literal, $param_type:ty, $param_desc:literal)
    ) => {
        #[utoipa::path(
            put,
            path = $path,
            tag = $tag,
            params(
                ($param_name = $param_type, Path, description = $param_desc),
            ),
            request_body(
                content_type = "application/json",
                description = $body_desc
            ),
            responses(
                (status = 200, description = "更新成功"),
                (status = 404, description = "资源不存在"),
            ),
        )]
    };
}

/// 简化 DELETE 请求的 OpenAPI 注解
#[macro_export]
macro_rules! api_delete {
    (
        $path:literal,
        $tag:literal,
        $desc:literal,
        param($param_name:literal, $param_type:ty, $param_desc:literal)
    ) => {
        #[utoipa::path(
            delete,
            path = $path,
            tag = $tag,
            params(
                ($param_name = $param_type, Path, description = $param_desc),
            ),
            responses(
                (status = 200, description = $desc),
                (status = 404, description = "资源不存在"),
            ),
        )]
    };
}
