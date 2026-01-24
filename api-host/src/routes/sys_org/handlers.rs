use axum::{Router, routing::{get, post, put, delete}, Json, extract::{Path, Query, State}};
use shared::{ApiResult, InputPage, InputFilter, OutputEntity, OutputPage, BatchDeleteInput, OutputFormat};
use application::{CreateSysOrgCommand, UpdateSysOrgCommand};
use crate::state::AppState;

/// 创建系统组织
#[utoipa::path(
    post,
    path = "/api/sys/orgs",
    tag = "sys-orgs",
    request_body = CreateSysOrgCommand,
    responses(
        (status = 200, description = "组织创建成功"),
    ),
)]
pub async fn create_org(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysOrgCommand>,
) -> Json<ApiResult<i64>> {
    match state.org_service.create_org(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 更新系统组织
#[utoipa::path(
    put,
    path = "/api/sys/orgs/{id}",
    tag = "sys-orgs",
    params(
        ("id" = i64, Path, description = "组织ID"),
    ),
    request_body = UpdateSysOrgCommand,
    responses(
        (status = 200, description = "更新成功"),
        (status = 404, description = "组织不存在"),
    ),
)]
pub async fn update_org(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateSysOrgCommand>,
) -> Json<ApiResult<()>> {
    let mut update_cmd = cmd;
    update_cmd.id = id;

    match state.org_service.update_org(update_cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取系统组织信息
#[utoipa::path(
    get,
    path = "/api/sys/orgs/{id}",
    tag = "sys-orgs",
    params(
        ("id" = i64, Path, description = "组织ID"),
    ),
    responses(
        (status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>),
        (status = 404, description = "组织不存在"),
    ),
)]
pub async fn get_org(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.org_service.get_org_by_id(id).await {
        Ok(Some(org)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(org)))),
        Ok(None) => Json(ApiResult::error(404, format!("组织 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 根据父级ID获取子组织列表
#[utoipa::path(
    get,
    path = "/api/sys/orgs/parent/{parent_id}",
    tag = "sys-orgs",
    params(
        ("parent_id" = i64, Path, description = "父级ID"),
    ),
    responses(
        (status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>),
    ),
)]
pub async fn get_orgs_by_parent(
    State(state): State<AppState>,
    Path(parent_id): Path<i64>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.org_service.get_orgs_by_parent_id(Some(parent_id)).await {
        Ok(orgs) => {
            let items: Vec<serde_json::Value> = orgs.into_iter()
                .map(|o| serde_json::json!(o))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取根组织列表（parent_id 为 None）
#[utoipa::path(
    get,
    path = "/api/sys/orgs/parent",
    tag = "sys-orgs",
    responses(
        (status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>),
    ),
)]
pub async fn get_orgs_by_parent_root(
    State(state): State<AppState>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.org_service.get_orgs_by_parent_id(None).await {
        Ok(orgs) => {
            let items: Vec<serde_json::Value> = orgs.into_iter()
                .map(|o| serde_json::json!(o))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 分页查询系统组织
#[utoipa::path(
    get,
    path = "/api/sys/orgs",
    tag = "sys-orgs",
    params(
        ("page" = Option<u32>, Query, description = "页码，默认1"),
        ("page_size" = Option<u32>, Query, description = "每页数量，默认20"),
    ),
    responses(
        (status = 200, description = "查询成功", body = OutputPage<serde_json::Value>),
    ),
)]
pub async fn list_orgs(
    State(state): State<AppState>,
    Query(input): Query<InputPage>,
) -> Json<ApiResult<OutputPage<serde_json::Value>>> {
    let pagination: shared::Pagination = input.into();
    match state.org_service.find_page(pagination).await {
        Ok(result) => {
            let items: Vec<serde_json::Value> = result.items.into_iter()
                .map(|o| serde_json::json!(o))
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

/// 删除系统组织（软删除）
#[utoipa::path(
    delete,
    path = "/api/sys/orgs/{id}",
    tag = "sys-orgs",
    params(
        ("id" = i64, Path, description = "组织ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "组织不存在"),
    ),
)]
pub async fn delete_org(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.org_service.delete_org(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 物理删除系统组织
#[utoipa::path(
    delete,
    path = "/api/sys/orgs/{id}/physical",
    tag = "sys-orgs",
    params(
        ("id" = i64, Path, description = "组织ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "组织不存在"),
    ),
)]
pub async fn physical_delete_org(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.org_service.physical_delete_org(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 批量删除系统组织
#[utoipa::path(
    post,
    path = "/api/sys/orgs/batch-delete",
    tag = "sys-orgs",
    request_body = BatchDeleteInput,
    responses(
        (status = 200, description = "删除成功"),
    ),
)]
pub async fn batch_delete_orgs(
    State(state): State<AppState>,
    Json(input): Json<BatchDeleteInput>,
) -> Json<ApiResult<usize>> {
    match state.org_service.batch_delete_orgs(input.ids, input.physical).await {
        Ok(count) => Json(ApiResult::success(count)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 查询所有系统组织（不分页）
#[utoipa::path(
    get,
    path = "/api/sys/orgs/all",
    tag = "sys-orgs",
    responses(
        (status = 200, description = "查询成功"),
    ),
)]
pub async fn list_all_orgs(
    State(state): State<AppState>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.org_service.find_all().await {
        Ok(orgs) => {
            let items: Vec<serde_json::Value> = orgs.into_iter()
                .map(|o| serde_json::json!(o))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册系统组织路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/orgs", post(create_org).get(list_orgs))
        .route("/api/sys/orgs/all", post(list_all_orgs))
        .route("/api/sys/orgs/batch-delete", post(batch_delete_orgs))
        .route("/api/sys/orgs/{id}", get(get_org).put(update_org).delete(delete_org))
        .route("/api/sys/orgs/{id}/physical", delete(physical_delete_org))
        .route("/api/sys/orgs/parent/{parent_id}", get(get_orgs_by_parent))
        .route("/api/sys/orgs/parent", get(get_orgs_by_parent_root))
}
