use axum::{Router, routing::{get, post}, Json, extract::{Path, State}};
use shared::{ApiResult, OutputEntity};
use application::{SysLoginLogService, CreateSysLoginLogCommand};
use crate::state::AppState;

/// 创建登录日志
#[utoipa::path(
    post,
    path = "/api/sys/login-logs",
    tag = "sys-login-log",
    request_body = CreateSysLoginLogCommand,
    responses((status = 200, description = "创建成功")),
)]
pub async fn create_login_log(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysLoginLogCommand>,
) -> Json<ApiResult<i64>> {
    match state.login_log_service.create_log(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取登录日志
#[utoipa::path(
    get,
    path = "/api/sys/login-logs/{id}",
    tag = "sys-login-log",
    params(("id" = i64, Path, description = "日志ID")),
    responses((status = 200, description = "获取成功", body = OutputEntity<serde_json::Value>)),
)]
pub async fn get_login_log(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<OutputEntity<serde_json::Value>>> {
    match state.login_log_service.get_log(id).await {
        Ok(Some(log)) => Json(ApiResult::success(OutputEntity::new(serde_json::json!(log)))),
        Ok(None) => Json(ApiResult::error(404, format!("登录日志 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册登录日志路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/login-logs", post(create_login_log))
        .route("/api/sys/login-logs/{id}", get(get_login_log))
}
