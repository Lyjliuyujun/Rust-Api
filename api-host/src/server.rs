/// 服务器启动模块
/// 
/// 负责HTTP服务器的启动和配置

use anyhow::Result;
use axum::Router;
use infrastructure::config::{AppConfig, SwaggerConfig};
use tracing::info;
use std::process::Command;

/// 启动HTTP服务器
pub async fn start_server(app: Router, config: &AppConfig) -> Result<()> {
    let addr = format!("{}:{}", config.server.host, config.server.port);
    info!("服务器启动在: {}", addr);
    
    // 如果启用了 Swagger 且配置了自动打开，在后台任务中打开浏览器
    if config.swagger.enabled && config.swagger.auto_open {
        let swagger_url = format!("http://localhost:{}/swagger-ui", config.server.port);
        tokio::spawn(async move {
            // 等待服务器启动
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            open_browser(&swagger_url);
        });
    }
    
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}

/// 打开浏览器（跨平台）
fn open_browser(url: &str) {
    #[cfg(not(target_os = "android"))]
    {
        #[cfg(target_os = "windows")]
        {
            if let Err(e) = Command::new("cmd")
                .args(["/C", "start", "", url])
                .spawn()
            {
                tracing::warn!("无法自动打开浏览器: {}", e);
            } else {
                tracing::info!("已在浏览器中打开 Swagger UI: {}", url);
            }
        }
        
        #[cfg(target_os = "macos")]
        {
            if let Err(e) = Command::new("open").arg(url).spawn() {
                tracing::warn!("无法自动打开浏览器: {}", e);
            } else {
                tracing::info!("已在浏览器中打开 Swagger UI: {}", url);
            }
        }
        
        #[cfg(all(not(target_os = "windows"), not(target_os = "macos"), not(target_os = "android")))]
        {
            if let Err(e) = Command::new("xdg-open").arg(url).spawn() {
                tracing::warn!("无法自动打开浏览器: {}", e);
            } else {
                tracing::info!("已在浏览器中打开 Swagger UI: {}", url);
            }
        }
    }
}
