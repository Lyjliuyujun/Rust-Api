/// 应用启动引导模块
/// 
/// 负责应用的初始化工作，包括：
/// - 日志初始化
/// - 配置加载
/// - 数据库连接池初始化
/// - 缓存服务初始化
/// - 雪花ID生成器初始化

use anyhow::Result;
use infrastructure::{load_config, init_logging, init_database_pool, init_cache_service};
use shared::init_snowflake_generator;
use infrastructure::config::AppConfig;
use tracing::info;

/// 初始化应用
/// 
/// 按顺序初始化所有基础设施组件
pub async fn bootstrap() -> Result<AppConfig> {
    // 1. 初始化日志（最先初始化，确保后续日志可以输出）
    init_logging();
    info!("日志系统初始化完成");
    
    // 2. 加载配置
    let config = load_config()?;
    info!("配置加载成功");
    
    // 3. 初始化数据库连接池
    init_database_pool(&config.database).await?;
    info!("数据库连接池初始化成功");
    
    // 4. 初始化缓存服务
    init_cache_service(&config.redis).await?;
    info!("缓存服务初始化成功");
    
    // 5. 初始化雪花ID生成器
    let combined_machine_id = config.snowflake.combined_machine_id();
    init_snowflake_generator(combined_machine_id)?;
    info!("雪花ID生成器初始化成功: machine_id={}", combined_machine_id);
    
    Ok(config)
}
