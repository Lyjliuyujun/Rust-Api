use anyhow::Result;
use axum::Router;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa_swagger_ui::SwaggerUi;
use crate::routes;
use crate::middleware;
use crate::openapi::ApiDoc;
use infrastructure::config::SwaggerConfig;

/// 创建应用路由
pub async fn create_app(swagger_config: &SwaggerConfig) -> Result<Router> {
    let mut app = Router::new();
    
    // 根据配置决定是否添加 Swagger UI
    if swagger_config.enabled {
        app = app.merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
        );
    }
    
    app = app
        .merge(routes::health::routes())
        .merge(routes::user::routes())
        .merge(routes::order::routes())
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn(middleware::auth::auth_middleware));
    
    Ok(app)
}
