use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};
use tracing::info;

/// 认证中间件（示例实现）
pub async fn auth_middleware(
    request: Request,
    next: Next,
) -> Response {
    // TODO: 实现JWT验证逻辑
    info!("认证中间件: {}", request.uri());
    
    next.run(request).await
}
