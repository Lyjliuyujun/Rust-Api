use axum::{Router, routing::{get, post}, Json, extract::Path};
use shared::ApiResult;
use application::{UserService, CreateUserCommand};
use uuid::Uuid;

/// 创建用户
/// 
/// 创建一个新用户
#[utoipa::path(
    post,
    path = "/api/users",
    tag = "users",
    request_body(
        content_type = "application/json",
        description = "用户创建信息，包含 username, email, password"
    ),
    responses(
        (status = 200, description = "用户创建成功"),
    ),
)]
pub async fn create_user(
    Json(_cmd): Json<CreateUserCommand>,
) -> Json<ApiResult<Uuid>> {
    // TODO: 实现实际的用户创建逻辑
    // 这里需要注入UserService
    Json(ApiResult::success(Uuid::new_v4()))
}

/// 获取用户信息
/// 
/// 根据用户ID获取用户详细信息
#[utoipa::path(
    get,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = String, Path, description = "用户ID"),
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 404, description = "用户不存在"),
    ),
)]
pub async fn get_user(
    Path(id): Path<Uuid>,
) -> Json<ApiResult<serde_json::Value>> {
    // TODO: 实现实际的用户查询逻辑
    Json(ApiResult::success(serde_json::json!({
        "id": id,
        "username": "test"
    })))
}

/// 注册用户路由
pub fn routes() -> Router {
    Router::new()
        .route("/api/users", post(create_user))
        .route("/api/users/{id}", get(get_user))
}
