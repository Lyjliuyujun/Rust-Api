use axum::{Router, routing::{get, post, put, delete}, Json, extract::{Path, Query, State}};
use shared::{ApiResult, InputPage, InputFilter, OutputEntity, OutputPage, BatchDeleteInput, OutputFormat};
use application::{CreateSysApiCommand, UpdateSysApiCommand};
use crate::state::AppState;

/// 创建系统API
#[utoipa::path(
    post,
    path = "/api/sys/apis",
    tag = "sys-apis",
    request_body = CreateSysApiCommand,
    responses(
        (status = 200, description = "API创建成功"),
    ),
)]
pub async fn create_api(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysApiCommand>,
) -> Json<ApiResult<i64>> {
    match state.api_service.create_api(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 更新系统API
#[utoipa::path(
    put,
    path = "/api/sys/apis/{id}",
    tag = "sys-apis",
    params(
        ("id" = i64, Path, description = "API ID"),
    ),
    request_body = UpdateSysApiCommand,
    responses(
        (status = 200, description = "更新成功"),
        (status = 404, description = "API不存在"),
    ),
)]
pub async fn update_api(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateSysApiCommand>,
) -> Json<ApiResult<()>> {
    let mut update_cmd = cmd;
    update_cmd.id = id;

    match state.api_service.update_api(update_cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取系统API信息
#[utoipa::path(
    get,
    path = "/api/sys/apis/{id}",
    tag = "sys-apis",
    params(
        ("id" = i64, Path, description = "API ID"),
    ),
    responses(
        (status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>),
        (status = 404, description = "API不存在"),
    ),
)]
pub async fn get_api(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.api_service.get_api_by_id(id).await {
        Ok(Some(api)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(api)))),
        Ok(None) => Json(ApiResult::error(404, format!("API {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 分页查询系统API
#[utoipa::path(
    get,
    path = "/api/sys/apis",
    tag = "sys-apis",
    params(
        ("page" = Option<u32>, Query, description = "页码，默认1"),
        ("page_size" = Option<u32>, Query, description = "每页数量，默认20"),
    ),
    responses(
        (status = 200, description = "查询成功", body = OutputPage<serde_json::Value>),
    ),
)]
pub async fn list_apis(
    State(state): State<AppState>,
    Query(input): Query<InputPage>,
) -> Json<ApiResult<OutputPage<serde_json::Value>>> {
    let pagination: shared::Pagination = input.into();
    match state.api_service.find_page(pagination).await {
        Ok(result) => {
            let items: Vec<serde_json::Value> = result.items.into_iter()
                .map(|a| serde_json::json!(a))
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

/// 删除系统API（软删除）
#[utoipa::path(
    delete,
    path = "/api/sys/apis/{id}",
    tag = "sys-apis",
    params(
        ("id" = i64, Path, description = "API ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "API不存在"),
    ),
)]
pub async fn delete_api(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.api_service.delete_api(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 物理删除系统API
#[utoipa::path(
    delete,
    path = "/api/sys/apis/{id}/physical",
    tag = "sys-apis",
    params(
        ("id" = i64, Path, description = "API ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "API不存在"),
    ),
)]
pub async fn physical_delete_api(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.api_service.physical_delete_api(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 批量删除系统API
#[utoipa::path(
    post,
    path = "/api/sys/apis/batch-delete",
    tag = "sys-apis",
    request_body = BatchDeleteInput,
    responses(
        (status = 200, description = "删除成功"),
    ),
)]
pub async fn batch_delete_apis(
    State(state): State<AppState>,
    Json(input): Json<BatchDeleteInput>,
) -> Json<ApiResult<usize>> {
    match state.api_service.batch_delete_apis(input.ids, input.physical).await {
        Ok(count) => Json(ApiResult::success(count)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 查询所有系统API（不分页）
#[utoipa::path(
    post,
    path = "/api/sys/apis/all",
    tag = "sys-apis",
    request_body = Option<InputFilter>,
    responses(
        (status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>),
    ),
)]
pub async fn list_all_apis(
    State(state): State<AppState>,
    Json(filter): Json<Option<shared::InputFilter>>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    // TODO: 根据 filter 进行过滤查询
    match state.api_service.find_all().await {
        Ok(apis) => {
            let items: Vec<serde_json::Value> = apis.into_iter()
                .map(|a| serde_json::json!(a))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册系统API路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/apis", post(create_api).get(list_apis))
        .route("/api/sys/apis/all", post(list_all_apis))
        .route("/api/sys/apis/batch-delete", post(batch_delete_apis))
        .route("/api/sys/apis/{id}", get(get_api).put(update_api).delete(delete_api))
        .route("/api/sys/apis/{id}/physical", delete(physical_delete_api))
}
