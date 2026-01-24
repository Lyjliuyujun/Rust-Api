use axum::{Router, routing::{get, post, put, delete}, Json, extract::{Path, Query, State}};
use shared::{ApiResult, InputPage, InputFilter, OutputEntity, OutputPage, BatchDeleteInput, OutputFormat};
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
        (status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>),
        (status = 404, description = "角色不存在"),
    ),
)]
pub async fn get_role(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.role_service.get_role_by_id(id).await {
        Ok(Some(role)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(role)))),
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
        (status = 200, description = "查询成功", body = OutputPage<serde_json::Value>),
    ),
)]
pub async fn list_roles(
    State(state): State<AppState>,
    Query(input): Query<InputPage>,
) -> Json<ApiResult<OutputPage<serde_json::Value>>> {
    let pagination: shared::Pagination = input.into();
    match state.role_service.find_page(pagination).await {
        Ok(result) => {
            let items: Vec<serde_json::Value> = result.items.into_iter()
                .map(|r| serde_json::json!(r))
                .collect();
            let output = OutputPage::new(
                items,
                result.total,
                result.page,
                result.page_size,
            );
            Json(ApiResult::success(output))
        },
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

/// 查询所有系统角色（不分页）
#[utoipa::path(
    post,
    path = "/api/sys/roles/all",
    tag = "sys-roles",
    request_body = Option<InputFilter>,
    responses(
        (status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>),
    ),
)]
pub async fn list_all_roles(
    State(state): State<AppState>,
    Json(filter): Json<Option<shared::InputFilter>>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    // TODO: 根据 filter 进行过滤查询
    match state.role_service.find_all().await {
        Ok(roles) => {
            let items: Vec<serde_json::Value> = roles.into_iter()
                .map(|r| serde_json::json!(r))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 物理删除系统角色
#[utoipa::path(
    delete,
    path = "/api/sys/roles/{id}/physical",
    tag = "sys-roles",
    params(
        ("id" = i64, Path, description = "角色ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "角色不存在"),
    ),
)]
pub async fn physical_delete_role(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.role_service.physical_delete_role(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 批量删除系统角色
#[utoipa::path(
    post,
    path = "/api/sys/roles/batch-delete",
    tag = "sys-roles",
    request_body = BatchDeleteInput,
    responses(
        (status = 200, description = "删除成功"),
    ),
)]
pub async fn batch_delete_roles(
    State(state): State<AppState>,
    Json(input): Json<BatchDeleteInput>,
) -> Json<ApiResult<usize>> {
    match state.role_service.batch_delete_roles(input.ids, input.physical).await {
        Ok(count) => Json(ApiResult::success(count)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册系统角色路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/roles", post(create_role).get(list_roles))
        .route("/api/sys/roles/all", post(list_all_roles))
        .route("/api/sys/roles/batch-delete", post(batch_delete_roles))
        .route("/api/sys/roles/{id}", get(get_role).put(update_role).delete(delete_role))
        .route("/api/sys/roles/{id}/physical", delete(physical_delete_role))
}
