use axum::{Router, routing::{get, post}, Json, extract::{Path, Query, State}};
use shared::{ApiResult, OutputEntity, OutputFormat};
use application::{SysAuditService, CreateSysAuditCommand};
use crate::state::AppState;
use serde::Deserialize;

/// 创建审计日志
#[utoipa::path(
    post,
    path = "/api/sys/audits",
    tag = "sys-audit",
    request_body = CreateSysAuditCommand,
    responses((status = 200, description = "创建成功")),
)]
pub async fn create_audit(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysAuditCommand>,
) -> Json<ApiResult<i64>> {
    match state.audit_service.create_audit(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取审计日志
#[utoipa::path(
    get,
    path = "/api/sys/audits/{id}",
    tag = "sys-audit",
    params(("id" = i64, Path, description = "审计日志ID")),
    responses((status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>)),
)]
pub async fn get_audit(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.audit_service.get_audit(id).await {
        Ok(Some(audit)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(audit)))),
        Ok(None) => Json(ApiResult::error(404, format!("审计日志 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 查询参数
#[derive(Debug, Deserialize)]
pub struct GetAuditsByEntityTypeQuery {
    pub tenant_id: Option<i64>,
}

/// 根据实体类型获取审计日志列表
#[utoipa::path(
    get,
    path = "/api/sys/audits/entity/{entity_type}",
    tag = "sys-audit",
    params(
        ("entity_type" = String, Path, description = "实体类型"),
        ("tenant_id" = Option<i64>, Query, description = "租户ID（可选）"),
    ),
    responses((status = 200, description = "获取成功", body = OutputFormat<serde_json::Value>)),
)]
pub async fn get_audits_by_entity_type(
    State(state): State<AppState>,
    Path(entity_type): Path<String>,
    Query(params): Query<GetAuditsByEntityTypeQuery>,
) -> Json<ApiResult<OutputFormat<serde_json::Value>>> {
    match state.audit_service.get_audits_by_entity_type(&entity_type, params.tenant_id).await {
        Ok(audits) => {
            let items: Vec<serde_json::Value> = audits.into_iter()
                .map(|a| serde_json::json!(a))
                .collect();
            Json(ApiResult::success(OutputFormat::new(items)))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册审计日志路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/audits", post(create_audit))
        .route("/api/sys/audits/{id}", get(get_audit))
        .route("/api/sys/audits/entity/{entity_type}", get(get_audits_by_entity_type))
}
