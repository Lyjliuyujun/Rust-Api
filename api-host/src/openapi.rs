use utoipa::OpenApi;
use crate::routes::health::HealthStatus;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::routes::health::health_check,
        crate::routes::user::create_user,
        crate::routes::user::get_user,
        crate::routes::order::create_order,
        crate::routes::order::get_order,
    ),
    components(schemas(
        HealthStatus,
    )),
    tags(
        (name = "health", description = "健康检查相关接口"),
        (name = "users", description = "用户管理相关接口"),
        (name = "orders", description = "订单管理相关接口"),
    ),
)]
pub struct ApiDoc;

// utoipa 5.4.0 使用 openapi() 关联函数
impl ApiDoc {
    pub fn openapi() -> utoipa::openapi::OpenApi {
        <ApiDoc as utoipa::OpenApi>::openapi()
    }
}

