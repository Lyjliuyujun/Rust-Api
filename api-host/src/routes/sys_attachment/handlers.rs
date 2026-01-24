use axum::{Router, routing::{get, post, put, delete}, Json, extract::{Path, Query, State}};
use shared::{ApiResult, InputPage, InputFilter, OutputEntity, OutputPage, BatchDeleteInput, OutputFormat};
use application::{SysAttachmentService, CreateSysAttachmentCommand, UpdateSysAttachmentCommand};
use crate::state::AppState;

/// 创建附件
#[utoipa::path(
    post,
    path = "/api/sys/attachments",
    tag = "sys-attachment",
    request_body = CreateSysAttachmentCommand,
    responses((status = 200, description = "创建成功")),
)]
pub async fn create_attachment(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysAttachmentCommand>,
) -> Json<ApiResult<i64>> {
    match state.attachment_service.create_attachment(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 更新附件
#[utoipa::path(
    put,
    path = "/api/sys/attachments/{id}",
    tag = "sys-attachment",
    params(("id" = i64, Path, description = "附件ID")),
    request_body = UpdateSysAttachmentCommand,
    responses((status = 200, description = "更新成功")),
)]
pub async fn update_attachment(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateSysAttachmentCommand>,
) -> Json<ApiResult<()>> {
    let mut update_cmd = cmd;
    update_cmd.id = id;
    match state.attachment_service.update_attachment(update_cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取附件
#[utoipa::path(
    get,
    path = "/api/sys/attachments/{id}",
    tag = "sys-attachment",
    params(("id" = i64, Path, description = "附件ID")),
    responses((status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>)),
)]
pub async fn get_attachment(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.attachment_service.get_attachment(id).await {
        Ok(Some(attachment)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(attachment)))),
        Ok(None) => Json(ApiResult::error(404, format!("附件 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 根据标签获取附件列表
#[utoipa::path(
    get,
    path = "/api/sys/attachments/tag/{tag}",
    tag = "sys-attachment",
    params(("tag" = String, Path, description = "标签")),
    responses((status = 200, description = "获取成功", body = OutputFormat<serde_json::Value>)),
)]
pub async fn get_attachments_by_tag(
    State(state): State<AppState>,
    Path(tag): Path<String>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.attachment_service.get_attachments_by_tag(&tag).await {
        Ok(attachments) => {
            let items: Vec<serde_json::Value> = attachments.into_iter()
                .map(|a| serde_json::json!(a))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 删除附件（软删除）
#[utoipa::path(
    delete,
    path = "/api/sys/attachments/{id}",
    tag = "sys-attachment",
    params(("id" = i64, Path, description = "附件ID")),
    responses((status = 200, description = "删除成功")),
)]
pub async fn delete_attachment(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.attachment_service.delete_attachment(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 物理删除附件
#[utoipa::path(
    delete,
    path = "/api/sys/attachments/{id}/physical",
    tag = "sys-attachment",
    params(("id" = i64, Path, description = "附件ID")),
    responses((status = 200, description = "删除成功")),
)]
pub async fn physical_delete_attachment(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.attachment_service.physical_delete_attachment(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 批量删除附件
#[utoipa::path(
    post,
    path = "/api/sys/attachments/batch-delete",
    tag = "sys-attachment",
    request_body = BatchDeleteInput,
    responses((status = 200, description = "删除成功")),
)]
pub async fn batch_delete_attachments(
    State(state): State<AppState>,
    Json(input): Json<BatchDeleteInput>,
) -> Json<ApiResult<usize>> {
    match state.attachment_service.batch_delete_attachments(input.ids, input.physical).await {
        Ok(count) => Json(ApiResult::success(count)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 查询所有附件（不分页）
#[utoipa::path(
    post,
    path = "/api/sys/attachments/all",
    tag = "sys-attachment",
    request_body = Option<InputFilter>,
    responses((status = 200, description = "查询成功", body = OutputFormat<serde_json::Value>)),
)]
pub async fn list_all_attachments(
    State(state): State<AppState>,
    Json(filter): Json<Option<shared::InputFilter>>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    // TODO: 根据 filter 进行过滤查询
    match state.attachment_service.find_all().await {
        Ok(attachments) => {
            let items: Vec<serde_json::Value> = attachments.into_iter()
                .map(|a| serde_json::json!(a))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册附件路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/attachments", post(create_attachment))
        .route("/api/sys/attachments/all", post(list_all_attachments))
        .route("/api/sys/attachments/batch-delete", post(batch_delete_attachments))
        .route("/api/sys/attachments/{id}", put(update_attachment).get(get_attachment).delete(delete_attachment))
        .route("/api/sys/attachments/{id}/physical", delete(physical_delete_attachment))
        .route("/api/sys/attachments/tag/{tag}", get(get_attachments_by_tag))
}
