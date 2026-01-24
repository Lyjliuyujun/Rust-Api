use axum::{Router, routing::{get, post, put, delete}, Json, extract::{Path, Query, State}};
use shared::{ApiResult, Pagination};
use application::{CreateSysUserCommand, UpdateSysUserCommand};
use crate::state::AppState;

/// 创建系统用户
#[utoipa::path(
    post,
    path = "/api/sys/users",
    tag = "sys-users",
    request_body = CreateSysUserCommand,
    responses(
        (status = 200, description = "用户创建成功"),
    ),
)]
pub async fn create_user(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysUserCommand>,
) -> Json<ApiResult<i64>> {
    match state.user_service.create_user(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 更新系统用户
#[utoipa::path(
    put,
    path = "/api/sys/users/{id}",
    tag = "sys-users",
    params(
        ("id" = i64, Path, description = "用户ID"),
    ),
    request_body = UpdateSysUserCommand,
    responses(
        (status = 200, description = "更新成功"),
        (status = 404, description = "用户不存在"),
    ),
)]
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateSysUserCommand>,
) -> Json<ApiResult<()>> {
    let mut update_cmd = cmd;
    update_cmd.id = id;

    match state.user_service.update_user(update_cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取系统用户信息
#[utoipa::path(
    get,
    path = "/api/sys/users/{id}",
    tag = "sys-users",
    params(
        ("id" = i64, Path, description = "用户ID"),
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 404, description = "用户不存在"),
    ),
)]
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<serde_json::Value>> {
    match state.user_service.get_user_by_id(id).await {
        Ok(Some(user)) => Json(ApiResult::success(serde_json::json!(user))),
        Ok(None) => Json(ApiResult::error(404, format!("用户 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 分页查询系统用户
#[utoipa::path(
    get,
    path = "/api/sys/users",
    tag = "sys-users",
    params(
        ("page" = Option<u32>, Query, description = "页码，默认1"),
        ("page_size" = Option<u32>, Query, description = "每页数量，默认20"),
    ),
    responses(
        (status = 200, description = "查询成功"),
    ),
)]
pub async fn list_users(
    State(state): State<AppState>,
    Query(pagination): Query<Pagination>,
) -> Json<ApiResult<serde_json::Value>> {
    match state.user_service.find_page(pagination).await {
        Ok(result) => Json(ApiResult::success(serde_json::json!(result))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 删除系统用户（软删除）
#[utoipa::path(
    delete,
    path = "/api/sys/users/{id}",
    tag = "sys-users",
    params(
        ("id" = i64, Path, description = "用户ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "用户不存在"),
    ),
)]
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.user_service.delete_user(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册系统用户路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/users", post(create_user).get(list_users))
        .route("/api/sys/users/{id}", get(get_user).put(update_user).delete(delete_user))
}
