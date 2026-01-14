use axum::{Router, routing::get, Json};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct HealthStatus {
    status: String,
    database: bool,
    redis: bool,
}

/// 健康检查
/// 
/// 返回服务的健康状态，包括数据库和 Redis 的连接状态
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "服务健康", body = HealthStatus),
    ),
)]
pub async fn health_check() -> Json<HealthStatus> {
    // TODO: 实现实际的健康检查逻辑
    Json(HealthStatus {
        status: "healthy".to_string(),
        database: true,
        redis: true,
    })
}

/// 注册健康检查路由
pub fn routes() -> Router {
    Router::new()
        .route("/health", get(health_check))
}
