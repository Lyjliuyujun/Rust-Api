#![allow(dead_code)]
#![allow(unused)]

use anyhow::Result;
use app::create_app;
use bootstrap::bootstrap;
use server::start_server;

mod app;
mod routes;
mod middleware;
mod openapi;
mod bootstrap;
mod server;
mod state;
#[macro_use]
mod macros;

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化应用（日志、配置、数据库、缓存、雪花ID等）
    let config = bootstrap().await?;
    
    // 创建应用路由
    let app = create_app(&config.swagger).await?;
    
    // 启动HTTP服务器
    start_server(app, &config).await?;
    
    Ok(())
}
