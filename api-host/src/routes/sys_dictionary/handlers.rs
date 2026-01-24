use axum::{Router, routing::{get, post, put, delete}, Json, extract::{Path, State}};
use shared::{ApiResult, InputFilter, OutputEntity, BatchDeleteInput, OutputFormat};
use application::{
    SysDictionaryHeaderService, CreateSysDictionaryHeaderCommand, UpdateSysDictionaryHeaderCommand,
    SysDictionaryEntryService, CreateSysDictionaryEntryCommand, UpdateSysDictionaryEntryCommand,
};
use crate::state::AppState;

// ========== 数据字典分类路由 ==========

/// 创建数据字典分类
#[utoipa::path(
    post,
    path = "/api/sys/dictionary/headers",
    tag = "sys-dictionary",
    request_body = CreateSysDictionaryHeaderCommand,
    responses((status = 200, description = "创建成功")),
)]
pub async fn create_header(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysDictionaryHeaderCommand>,
) -> Json<ApiResult<i64>> {
    match state.dictionary_header_service.create_header(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 更新数据字典分类
#[utoipa::path(
    put,
    path = "/api/sys/dictionary/headers/{id}",
    tag = "sys-dictionary",
    params(("id" = i64, Path, description = "字典分类ID")),
    request_body = UpdateSysDictionaryHeaderCommand,
    responses((status = 200, description = "更新成功")),
)]
pub async fn update_header(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateSysDictionaryHeaderCommand>,
) -> Json<ApiResult<()>> {
    let mut update_cmd = cmd;
    update_cmd.id = id;
    match state.dictionary_header_service.update_header(update_cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取数据字典分类
#[utoipa::path(
    get,
    path = "/api/sys/dictionary/headers/{id}",
    tag = "sys-dictionary",
    params(("id" = i64, Path, description = "字典分类ID")),
    responses((status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>)),
)]
pub async fn get_header(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.dictionary_header_service.get_header(id).await {
        Ok(Some(header)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(header)))),
        Ok(None) => Json(ApiResult::error(404, format!("字典分类 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 根据编码获取数据字典分类
#[utoipa::path(
    get,
    path = "/api/sys/dictionary/headers/code/{code}",
    tag = "sys-dictionary",
    params(("code" = String, Path, description = "字典编码")),
    responses((status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>)),
)]
pub async fn get_header_by_code(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.dictionary_header_service.get_header_by_code(&code).await {
        Ok(Some(header)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(header)))),
        Ok(None) => Json(ApiResult::error(404, format!("字典分类 {} 不存在", code))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 删除数据字典分类（软删除）
#[utoipa::path(
    delete,
    path = "/api/sys/dictionary/headers/{id}",
    tag = "sys-dictionary",
    params(("id" = i64, Path, description = "字典分类ID")),
    responses((status = 200, description = "删除成功")),
)]
pub async fn delete_header(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.dictionary_header_service.delete_header(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 物理删除数据字典分类
#[utoipa::path(
    delete,
    path = "/api/sys/dictionary/headers/{id}/physical",
    tag = "sys-dictionary",
    params(("id" = i64, Path, description = "字典分类ID")),
    responses((status = 200, description = "删除成功")),
)]
pub async fn physical_delete_header(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.dictionary_header_service.physical_delete_header(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 批量删除数据字典分类
#[utoipa::path(
    post,
    path = "/api/sys/dictionary/headers/batch-delete",
    tag = "sys-dictionary",
    request_body = BatchDeleteInput,
    responses((status = 200, description = "删除成功")),
)]
pub async fn batch_delete_headers(
    State(state): State<AppState>,
    Json(input): Json<BatchDeleteInput>,
) -> Json<ApiResult<usize>> {
    match state.dictionary_header_service.batch_delete_headers(input.ids, input.physical).await {
        Ok(count) => Json(ApiResult::success(count)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 查询所有数据字典分类（不分页）
#[utoipa::path(
    post,
    path = "/api/sys/dictionary/headers/all",
    tag = "sys-dictionary",
    request_body = Option<InputFilter>,
    responses((status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>)),
)]
pub async fn list_all_headers(
    State(state): State<AppState>,
    Json(filter): Json<Option<shared::InputFilter>>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    // TODO: 根据 filter 进行过滤查询
    match state.dictionary_header_service.find_all().await {
        Ok(headers) => {
            let items: Vec<serde_json::Value> = headers.into_iter()
                .map(|h| serde_json::json!(h))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

// ========== 数据字典明细路由 ==========

/// 创建数据字典明细
#[utoipa::path(
    post,
    path = "/api/sys/dictionary/entries",
    tag = "sys-dictionary",
    request_body = CreateSysDictionaryEntryCommand,
    responses((status = 200, description = "创建成功")),
)]
pub async fn create_entry(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysDictionaryEntryCommand>,
) -> Json<ApiResult<i64>> {
    match state.dictionary_entry_service.create_entry(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 更新数据字典明细
#[utoipa::path(
    put,
    path = "/api/sys/dictionary/entries/{id}",
    tag = "sys-dictionary",
    params(("id" = i64, Path, description = "字典明细ID")),
    request_body = UpdateSysDictionaryEntryCommand,
    responses((status = 200, description = "更新成功")),
)]
pub async fn update_entry(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateSysDictionaryEntryCommand>,
) -> Json<ApiResult<()>> {
    let mut update_cmd = cmd;
    update_cmd.id = id;
    match state.dictionary_entry_service.update_entry(update_cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取数据字典明细
#[utoipa::path(
    get,
    path = "/api/sys/dictionary/entries/{id}",
    tag = "sys-dictionary",
    params(("id" = i64, Path, description = "字典明细ID")),
    responses((status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>)),
)]
pub async fn get_entry(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.dictionary_entry_service.get_entry(id).await {
        Ok(Some(entry)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(entry)))),
        Ok(None) => Json(ApiResult::error(404, format!("字典明细 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 根据字典分类ID获取明细列表
#[utoipa::path(
    get,
    path = "/api/sys/dictionary/entries/header/{header_id}",
    tag = "sys-dictionary",
    params(("header_id" = i64, Path, description = "字典分类ID")),
    responses((status = 200, description = "获取成功", body = OutputFormat<serde_json::Value>)),
)]
pub async fn get_entries_by_header_id(
    State(state): State<AppState>,
    Path(header_id): Path<i64>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.dictionary_entry_service.get_entries_by_header_id(header_id).await {
        Ok(entries) => {
            let items: Vec<serde_json::Value> = entries.into_iter()
                .map(|e| serde_json::json!(e))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 删除数据字典明细（软删除）
#[utoipa::path(
    delete,
    path = "/api/sys/dictionary/entries/{id}",
    tag = "sys-dictionary",
    params(("id" = i64, Path, description = "字典明细ID")),
    responses((status = 200, description = "删除成功")),
)]
pub async fn delete_entry(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.dictionary_entry_service.delete_entry(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 物理删除数据字典明细
#[utoipa::path(
    delete,
    path = "/api/sys/dictionary/entries/{id}/physical",
    tag = "sys-dictionary",
    params(("id" = i64, Path, description = "字典明细ID")),
    responses((status = 200, description = "删除成功")),
)]
pub async fn physical_delete_entry(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.dictionary_entry_service.physical_delete_entry(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 批量删除数据字典明细
#[utoipa::path(
    post,
    path = "/api/sys/dictionary/entries/batch-delete",
    tag = "sys-dictionary",
    request_body = BatchDeleteInput,
    responses((status = 200, description = "删除成功")),
)]
pub async fn batch_delete_entries(
    State(state): State<AppState>,
    Json(input): Json<BatchDeleteInput>,
) -> Json<ApiResult<usize>> {
    match state.dictionary_entry_service.batch_delete_entries(input.ids, input.physical).await {
        Ok(count) => Json(ApiResult::success(count)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 查询所有数据字典明细（不分页）
#[utoipa::path(
    post,
    path = "/api/sys/dictionary/entries/all",
    tag = "sys-dictionary",
    request_body = Option<InputFilter>,
    responses((status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>)),
)]
pub async fn list_all_entries(
    State(state): State<AppState>,
    Json(filter): Json<Option<shared::InputFilter>>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    // TODO: 根据 filter 进行过滤查询
    match state.dictionary_entry_service.find_all().await {
        Ok(entries) => {
            let items: Vec<serde_json::Value> = entries.into_iter()
                .map(|e| serde_json::json!(e))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册数据字典路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/dictionary/headers", post(create_header))
        .route("/api/sys/dictionary/headers/all", post(list_all_headers))
        .route("/api/sys/dictionary/headers/batch-delete", post(batch_delete_headers))
        .route("/api/sys/dictionary/headers/{id}", put(update_header).get(get_header).delete(delete_header))
        .route("/api/sys/dictionary/headers/{id}/physical", delete(physical_delete_header))
        .route("/api/sys/dictionary/headers/code/{code}", get(get_header_by_code))
        .route("/api/sys/dictionary/entries", post(create_entry))
        .route("/api/sys/dictionary/entries/all", post(list_all_entries))
        .route("/api/sys/dictionary/entries/batch-delete", post(batch_delete_entries))
        .route("/api/sys/dictionary/entries/{id}", put(update_entry).get(get_entry).delete(delete_entry))
        .route("/api/sys/dictionary/entries/{id}/physical", delete(physical_delete_entry))
        .route("/api/sys/dictionary/entries/header/{header_id}", get(get_entries_by_header_id))
}
