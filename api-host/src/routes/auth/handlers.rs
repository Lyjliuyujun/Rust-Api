use axum::{Router, routing::post, Json, extract::State};
use shared::ApiResult;
use application::{LoginRequest, LoginResponse, RefreshTokenRequest, RefreshTokenResponse, UserInfoResponse};
use crate::state::AppState;

/// 用户登录
#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "登录成功"),
        (status = 401, description = "用户名或密码错误"),
    ),
)]
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Json<ApiResult<LoginResponse>> {
    match state.auth_service.login(req).await {
        Ok(response) => Json(ApiResult::success(response)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 刷新 Token
#[utoipa::path(
    post,
    path = "/api/auth/refresh",
    tag = "auth",
    request_body = RefreshTokenRequest,
    responses(
        (status = 200, description = "刷新成功"),
        (status = 401, description = "Refresh Token 无效或已过期"),
    ),
)]
pub async fn refresh_token(
    State(state): State<AppState>,
    Json(req): Json<RefreshTokenRequest>,
) -> Json<ApiResult<RefreshTokenResponse>> {
    match state.auth_service.refresh_token(req).await {
        Ok(response) => Json(ApiResult::success(response)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取用户信息
#[utoipa::path(
    get,
    path = "/api/auth/user-info",
    tag = "auth",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 401, description = "未授权"),
    ),
)]
pub async fn get_user_info(
    State(state): State<AppState>,
    // TODO: 从 Token 中提取用户ID
) -> Json<ApiResult<UserInfoResponse>> {
    // TODO: 实现从 Token 中提取用户ID
    Json(ApiResult::error(501, "功能待实现".to_string()))
}

/// 注册认证路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/auth/login", post(login))
        .route("/api/auth/refresh", post(refresh_token))
        .route("/api/auth/user-info", axum::routing::get(get_user_info))
}
