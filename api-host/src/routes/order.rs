use axum::{Router, routing::{get, post}, Json, extract::Path};
use shared::{ApiResult, OrderId};
use application::CreateOrderCommand;

/// 创建订单
/// 
/// 创建一个新订单
#[utoipa::path(
    post,
    path = "/api/orders",
    tag = "orders",
    request_body(
        content_type = "application/json",
        description = "订单创建信息"
    ),
    responses(
        (status = 200, description = "订单创建成功"),
    ),
)]
pub async fn create_order(
    Json(_cmd): Json<CreateOrderCommand>,
) -> Json<ApiResult<OrderId>> {
    // TODO: 实现实际的订单创建逻辑
    Json(ApiResult::success(0))
}

/// 获取订单信息
/// 
/// 根据订单ID获取订单详细信息
#[utoipa::path(
    get,
    path = "/api/orders/{id}",
    tag = "orders",
    params(
        ("id" = i64, Path, description = "订单ID"),
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 404, description = "订单不存在"),
    ),
)]
pub async fn get_order(
    Path(id): Path<OrderId>,
) -> Json<ApiResult<serde_json::Value>> {
    // TODO: 实现实际的订单查询逻辑
    Json(ApiResult::success(serde_json::json!({
        "id": id,
        "status": "pending"
    })))
}

/// 注册订单路由
pub fn routes() -> Router {
    Router::new()
        .route("/api/orders", post(create_order))
        .route("/api/orders/{id}", get(get_order))
}
