use axum::{Router, routing::{get, post, put, delete}, Json, extract::{Path, Query, State}};
use shared::{ApiResult, InputPage, InputFilter, OutputEntity, OutputPage, BatchDeleteInput, OutputFormat};
use application::{CreateSysResourceCommand, UpdateSysResourceCommand};
use crate::state::AppState;

/// 创建系统资源
#[utoipa::path(
    post,
    path = "/api/sys/resources",
    tag = "sys-resources",
    request_body = CreateSysResourceCommand,
    responses(
        (status = 200, description = "资源创建成功"),
    ),
)]
pub async fn create_resource(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysResourceCommand>,
) -> Json<ApiResult<i64>> {
    match state.resource_service.create_resource(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 更新系统资源
#[utoipa::path(
    put,
    path = "/api/sys/resources/{id}",
    tag = "sys-resources",
    params(
        ("id" = i64, Path, description = "资源ID"),
    ),
    request_body = UpdateSysResourceCommand,
    responses(
        (status = 200, description = "更新成功"),
        (status = 404, description = "资源不存在"),
    ),
)]
pub async fn update_resource(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateSysResourceCommand>,
) -> Json<ApiResult<()>> {
    let mut update_cmd = cmd;
    update_cmd.id = id;

    match state.resource_service.update_resource(update_cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取系统资源信息
#[utoipa::path(
    get,
    path = "/api/sys/resources/{id}",
    tag = "sys-resources",
    params(
        ("id" = i64, Path, description = "资源ID"),
    ),
    responses(
        (status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>),
        (status = 404, description = "资源不存在"),
    ),
)]
pub async fn get_resource(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.resource_service.get_resource_by_id(id).await {
        Ok(Some(resource)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(resource)))),
        Ok(None) => Json(ApiResult::error(404, format!("资源 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 根据父级ID获取子资源列表
#[utoipa::path(
    get,
    path = "/api/sys/resources/parent/{parent_id}",
    tag = "sys-resources",
    params(
        ("parent_id" = i64, Path, description = "父级ID"),
    ),
    responses(
        (status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>),
    ),
)]
pub async fn get_resources_by_parent(
    State(state): State<AppState>,
    Path(parent_id): Path<i64>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.resource_service.get_resources_by_parent_id(Some(parent_id)).await {
        Ok(resources) => {
            let items: Vec<serde_json::Value> = resources.into_iter()
                .map(|r| serde_json::json!(r))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取根资源列表（parent_id 为 None）
#[utoipa::path(
    get,
    path = "/api/sys/resources/parent",
    tag = "sys-resources",
    responses(
        (status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>),
    ),
)]
pub async fn get_resources_by_parent_root(
    State(state): State<AppState>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.resource_service.get_resources_by_parent_id(None).await {
        Ok(resources) => {
            let items: Vec<serde_json::Value> = resources.into_iter()
                .map(|r| serde_json::json!(r))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 根据资源类型获取资源列表
#[utoipa::path(
    get,
    path = "/api/sys/resources/type/{resource_type}",
    tag = "sys-resources",
    params(
        ("resource_type" = i32, Path, description = "资源类型（1-分组，2-菜单，3-能力）"),
    ),
    responses(
        (status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>),
    ),
)]
pub async fn get_resources_by_type(
    State(state): State<AppState>,
    Path(resource_type): Path<i32>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.resource_service.get_resources_by_type(resource_type).await {
        Ok(resources) => {
            let items: Vec<serde_json::Value> = resources.into_iter()
                .map(|r| serde_json::json!(r))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 分页查询系统资源
#[utoipa::path(
    get,
    path = "/api/sys/resources",
    tag = "sys-resources",
    params(
        ("page" = Option<u32>, Query, description = "页码，默认1"),
        ("page_size" = Option<u32>, Query, description = "每页数量，默认20"),
    ),
    responses(
        (status = 200, description = "查询成功", body = OutputPage<serde_json::Value>),
    ),
)]
pub async fn list_resources(
    State(state): State<AppState>,
    Query(input): Query<InputPage>,
) -> Json<ApiResult<OutputPage<serde_json::Value>>> {
    let pagination: shared::Pagination = input.into();
    match state.resource_service.find_page(pagination).await {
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

/// 删除系统资源（软删除）
#[utoipa::path(
    delete,
    path = "/api/sys/resources/{id}",
    tag = "sys-resources",
    params(
        ("id" = i64, Path, description = "资源ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "资源不存在"),
    ),
)]
pub async fn delete_resource(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.resource_service.delete_resource(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 物理删除系统资源
#[utoipa::path(
    delete,
    path = "/api/sys/resources/{id}/physical",
    tag = "sys-resources",
    params(
        ("id" = i64, Path, description = "资源ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "资源不存在"),
    ),
)]
pub async fn physical_delete_resource(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.resource_service.physical_delete_resource(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 批量删除系统资源
#[utoipa::path(
    post,
    path = "/api/sys/resources/batch-delete",
    tag = "sys-resources",
    request_body = BatchDeleteInput,
    responses(
        (status = 200, description = "删除成功"),
    ),
)]
pub async fn batch_delete_resources(
    State(state): State<AppState>,
    Json(input): Json<BatchDeleteInput>,
) -> Json<ApiResult<usize>> {
    match state.resource_service.batch_delete_resources(input.ids, input.physical).await {
        Ok(count) => Json(ApiResult::success(count)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 查询所有系统资源（不分页）
#[utoipa::path(
    post,
    path = "/api/sys/resources/all",
    tag = "sys-resources",
    request_body = Option<InputFilter>,
    responses(
        (status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>),
    ),
)]
pub async fn list_all_resources(
    State(state): State<AppState>,
    Json(filter): Json<Option<shared::InputFilter>>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    // TODO: 根据 filter 进行过滤查询
    match state.resource_service.find_all().await {
        Ok(resources) => {
            let items: Vec<serde_json::Value> = resources.into_iter()
                .map(|r| serde_json::json!(r))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册系统资源路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/resources", post(create_resource).get(list_resources))
        .route("/api/sys/resources/all", post(list_all_resources))
        .route("/api/sys/resources/batch-delete", post(batch_delete_resources))
        .route("/api/sys/resources/{id}", get(get_resource).put(update_resource).delete(delete_resource))
        .route("/api/sys/resources/{id}/physical", delete(physical_delete_resource))
        .route("/api/sys/resources/parent/{parent_id}", get(get_resources_by_parent))
        .route("/api/sys/resources/parent", get(get_resources_by_parent_root))
        .route("/api/sys/resources/type/{resource_type}", get(get_resources_by_type))
}
