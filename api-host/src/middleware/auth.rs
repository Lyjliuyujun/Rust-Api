//! 认证中间件
//! 
//! 实现 JWT Token 验证和用户信息注入

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
    http::{StatusCode, HeaderMap},
};
use tracing::{info, warn};
use crate::state::AppState;
use shared::auth::UserContext;

/// 从请求头提取 Token
fn extract_token(headers: &HeaderMap) -> Option<String> {
    // 从 Authorization 头提取：Bearer <token>
    if let Some(auth_header) = headers.get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                return Some(auth_str[7..].to_string());
            }
        }
    }
    
    // 也可以从 Cookie 中提取（可选）
    // TODO: 如果需要支持 Cookie，可以在这里添加
    
    None
}

/// 检查是否为公开接口（无需认证）
fn is_public_api(uri: &str) -> bool {
    // 公开接口列表
    let public_paths = [
        "/api/auth/login",
        "/api/auth/refresh",
        "/swagger-ui",
        "/api-docs",
        "/health",
    ];
    
    public_paths.iter().any(|path| uri.starts_with(path))
}

/// 认证中间件
/// 
/// 功能：
/// 1. 提取 JWT Token（从 Authorization 头）
/// 2. 验证 Token 有效性
/// 3. 将用户信息注入到请求扩展中
/// 4. 对于公开接口，跳过验证
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let uri = request.uri().path().to_string();
    let headers = request.headers();
    
    // 检查是否为公开接口
    if is_public_api(&uri) {
        info!("公开接口，跳过认证: {}", uri);
        return next.run(request).await;
    }
    
    // 提取 Token
    let token = match extract_token(&headers) {
        Some(token) => token,
        None => {
            warn!("未找到 Token: {}", uri);
            return Response::builder()
                .status(StatusCode::UNAUTHORIZED)
                .header("Content-Type", "application/json")
                .body(axum::body::Body::from(r#"{"error":"未授权：缺少 Token"}"#))
                .unwrap();
        }
    };
    
    // 验证 Token（从 State 中获取 JWT 服务）
    let claims = match state.jwt_service.verify_token(&token) {
        Ok(claims) => claims,
        Err(e) => {
            warn!("Token 验证失败: {} - {}", uri, e);
            return Response::builder()
                .status(StatusCode::UNAUTHORIZED)
                .header("Content-Type", "application/json")
                .body(axum::body::Body::from(r#"{"error":"未授权：Token 无效或已过期"}"#))
                .unwrap();
        }
    };
    
    // 将用户信息注入到请求扩展中
    let user_id = match claims.sub.parse::<i64>() {
        Ok(id) => id,
        Err(e) => {
            warn!("解析用户ID失败: {} - {}", uri, e);
            return Response::builder()
                .status(StatusCode::UNAUTHORIZED)
                .header("Content-Type", "application/json")
                .body(axum::body::Body::from(r#"{"error":"未授权：Token 格式错误"}"#))
                .unwrap();
        }
    };
    
    let username = claims.username.clone();
    let user_context = UserContext::new(
        user_id,
        username.clone(),
        claims.name.clone(),
        claims.user_type,
        claims.roles.clone(),
    );
    
    request.extensions_mut().insert(user_context);
    info!("用户认证成功: {} - {}", uri, username);
    
    next.run(request).await
}
