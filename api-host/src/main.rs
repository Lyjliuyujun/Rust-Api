#![allow(dead_code)]
#![allow(unused)]

use anyhow::Result;
use infrastructure::{load_config, init_logging, init_database_pool, init_cache_service};
use tracing::info;
use app::create_app;

mod app;
mod routes;
mod middleware;
mod openapi;
#[macro_use]
mod macros;

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    init_logging();
    
    // 加载配置
    let config = load_config()?;
    info!("配置加载成功: {:?}", config);
    
    // 初始化数据库连接池
    init_database_pool(&config.database).await?;
    info!("数据库连接池初始化成功");
    
    // 初始化缓存服务
    init_cache_service(&config.redis).await?;
    info!("缓存服务初始化成功");
    
    // 创建应用
    let app = create_app(&config.swagger).await?;
    
    // 启动服务器
    let addr = format!("{}:{}", config.server.host, config.server.port);
    info!("服务器启动在: {}", addr);
    
    // 如果启用了 Swagger 且配置了自动打开，在后台任务中打开浏览器
    if config.swagger.enabled && config.swagger.auto_open {
        let swagger_url = format!("http://localhost:{}/swagger-ui", config.server.port);
        tokio::spawn(async move {
            // 等待服务器启动
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            #[cfg(not(target_os = "android"))]
            {
                use std::process::Command;
                #[cfg(target_os = "windows")]
                {
                    if let Err(e) = Command::new("cmd")
                        .args(["/C", "start", "", &swagger_url])
                        .spawn()
                    {
                        tracing::warn!("无法自动打开浏览器: {}", e);
                    } else {
                        tracing::info!("已在浏览器中打开 Swagger UI: {}", swagger_url);
                    }
                }
                #[cfg(target_os = "macos")]
                {
                    if let Err(e) = Command::new("open").arg(&swagger_url).spawn() {
                        tracing::warn!("无法自动打开浏览器: {}", e);
                    } else {
                        tracing::info!("已在浏览器中打开 Swagger UI: {}", swagger_url);
                    }
                }
                #[cfg(all(not(target_os = "windows"), not(target_os = "macos"), not(target_os = "android")))]
                {
                    if let Err(e) = Command::new("xdg-open").arg(&swagger_url).spawn() {
                        tracing::warn!("无法自动打开浏览器: {}", e);
                    } else {
                        tracing::info!("已在浏览器中打开 Swagger UI: {}", swagger_url);
                    }
                }
            }
        });
    }
    
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}
