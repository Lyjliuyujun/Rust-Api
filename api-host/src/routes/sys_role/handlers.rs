use axum::{Router, routing::{get, post, put, delete}, Json, extract::{Path, Query, State}};
use shared::{ApiResult, Pagination};
use application::{CreateSysRoleCommand, UpdateSysRoleCommand};
use crate::state::AppState;

/// 创建系统角色
#[utoipa::path(
    post,
    path = "/api/sys/roles",
    tag = "sys-roles",
    request_body = CreateSysRoleCommand,
    responses(
        (status = 200, description = "角色创建成功"),
    ),
)]
pub async fn create_role(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysRoleCommand>,
) -> Json<ApiResult<i64>> {
    match state.role_service.create_role(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 更新系统角色
#[utoipa::path(
    put,
    path = "/api/sys/roles/{id}",
    tag = "sys-roles",
    params(
        ("id" = i64, Path, description = "角色ID"),
    ),
    request_body = UpdateSysRoleCommand,
    responses(
        (status = 200, description = "更新成功"),
        (status = 404, description = "角色不存在"),
    ),
)]
pub async fn update_role(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateSysRoleCommand>,
) -> Json<ApiResult<()>> {
    let mut update_cmd = cmd;
    update_cmd.id = id;

    match state.role_service.update_role(update_cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取系统角色信息
#[utoipa::path(
    get,
    path = "/api/sys/roles/{id}",
    tag = "sys-roles",
    params(
        ("id" = i64, Path, description = "角色ID"),
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 404, description = "角色不存在"),
    ),
)]
pub async fn get_role(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<serde_json::Value>> {
    match state.role_service.get_role_by_id(id).await {
        Ok(Some(role)) => Json(ApiResult::success(serde_json::json!(role))),
        Ok(None) => Json(ApiResult::error(404, format!("角色 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 分页查询系统角色
#[utoipa::path(
    get,
    path = "/api/sys/roles",
    tag = "sys-roles",
    params(
        ("page" = Option<u32>, Query, description = "页码，默认1"),
        ("page_size" = Option<u32>, Query, description = "每页数量，默认20"),
    ),
    responses(
        (status = 200, description = "查询成功"),
    ),
)]
pub async fn list_roles(
    State(state): State<AppState>,
    Query(pagination): Query<Pagination>,
) -> Json<ApiResult<serde_json::Value>> {
    match state.role_service.find_page(pagination).await {
        Ok(result) => Json(ApiResult::success(serde_json::json!(result))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 删除系统角色（软删除）
#[utoipa::path(
    delete,
    path = "/api/sys/roles/{id}",
    tag = "sys-roles",
    params(
        ("id" = i64, Path, description = "角色ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "角色不存在"),
    ),
)]
pub async fn delete_role(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.role_service.delete_role(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册系统角色路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/roles", post(create_role).get(list_roles))
        .route("/api/sys/roles/{id}", get(get_role).put(update_role).delete(delete_role))
}
