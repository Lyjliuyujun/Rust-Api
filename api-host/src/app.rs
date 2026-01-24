use anyhow::Result;
use axum::Router;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa_swagger_ui::SwaggerUi;
use crate::routes;
use crate::middleware;
use crate::openapi::ApiDoc;
use crate::state::AppState;
use infrastructure::config::SwaggerConfig;

/// 创建应用路由
pub async fn create_app(swagger_config: &SwaggerConfig) -> Result<Router<()>> {
    // 创建应用状态（包含所有服务实例）
    let state = AppState::new();
    
    let mut app = Router::new();
    
    // 根据配置决定是否添加 Swagger UI
    if swagger_config.enabled {
        app = app.merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
        );
    }
    
    let app: Router<()> = app
        .merge(routes::auth::routes())  // 认证路由不需要认证中间件
        .merge(routes::upload::routes())  // 上传路由需要认证
        .merge(routes::sys_user::routes())
        .merge(routes::sys_role::routes())
        .merge(routes::sys_org::routes())
        .merge(routes::sys_resource::routes())
        .merge(routes::sys_api::routes())
        .merge(routes::sys_dictionary::routes())
        .merge(routes::sys_attachment::routes())
        .merge(routes::sys_login_log::routes())
        .merge(routes::sys_audit::routes())
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            middleware::auth::auth_middleware,
        ))
        .with_state(state);  // 注入应用状态，得到 Router<()> 方可 serve
    
    Ok(app)
}
