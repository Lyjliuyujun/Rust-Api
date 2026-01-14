use config::{Config, File, Environment};
use serde::Deserialize;
use std::env;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub server: ServerConfig,
    pub logging: LoggingConfig,
    #[serde(default)]
    pub swagger: SwaggerConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub master_url: String,
    #[serde(default)]
    pub slave_urls: Vec<String>,
    pub max_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RedisConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SwaggerConfig {
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default = "default_auto_open")]
    pub auto_open: bool,
}

impl Default for SwaggerConfig {
    fn default() -> Self {
        Self {
            enabled: default_enabled(),
            auto_open: default_auto_open(),
        }
    }
}

fn default_enabled() -> bool {
    true
}

fn default_auto_open() -> bool {
    false
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            database: DatabaseConfig {
                master_url: String::new(), // 必须从配置文件或环境变量读取
                slave_urls: vec![],
                max_connections: 50,
            },
            redis: RedisConfig {
                url: String::new(), // 必须从配置文件或环境变量读取
                max_connections: 10,
            },
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 3000,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                format: "json".to_string(),
            },
            swagger: SwaggerConfig {
                enabled: true,
                auto_open: false,
            },
        }
    }
}

/// 获取配置文件路径
/// 
/// 优先级：
/// 1. CONFIG_PATH 环境变量（完整配置文件路径，如：/path/to/config.toml）
/// 2. CONFIG_DIR 环境变量（配置文件目录，如：/path/to/config，会查找 app.toml 和 app.{env}.toml）
/// 3. 默认使用相对路径 "config/app"
fn get_config_paths() -> (Option<String>, Option<String>) {
    // 优先级1: CONFIG_PATH - 指定完整的配置文件路径
    if let Ok(config_path) = env::var("CONFIG_PATH") {
        // 直接返回，让 config crate 处理文件不存在的情况
        return (Some(config_path), None);
    }
    
    // 优先级2: CONFIG_DIR - 指定配置文件目录
    if let Ok(config_dir) = env::var("CONFIG_DIR") {
        let env = env::var("ENV").unwrap_or_else(|_| "development".to_string());
        let base_path = PathBuf::from(&config_dir).join("app.toml");
        let env_path = PathBuf::from(&config_dir).join(format!("app.{}.toml", env));
        
        return (
            base_path.to_str().map(|s| s.to_string()),
            env_path.to_str().map(|s| s.to_string()),
        );
    }
    
    // 优先级3: 默认相对路径
    // 配置文件位于 api-host/config/app.toml
    // 如果从项目根目录运行，使用 "api-host/config/app"
    // 如果从 api-host 目录运行，使用 "config/app"
    let env = env::var("ENV").unwrap_or_else(|_| "development".to_string());
    
    // 默认使用 api-host/config/app（从项目根目录运行时的路径）
    // 如果文件不存在，config crate 会尝试其他路径或报错
    (
        Some("api-host/config/app".to_string()),
        Some(format!("api-host/config/app.{}", env)),
    )
}

/// 加载应用配置
/// 
/// 配置加载优先级（从低到高）：
/// 1. 配置文件（config/app.toml 或 CONFIG_PATH/CONFIG_DIR 指定的路径）
/// 2. 环境特定配置文件（config/app.{ENV}.toml）
/// 3. 环境变量（APP_* 前缀，优先级最高）
/// 
/// 配置文件路径可以通过以下环境变量指定：
/// - CONFIG_PATH: 完整的配置文件路径（如：/etc/rust-api/config.toml）
/// - CONFIG_DIR: 配置文件目录（如：/etc/rust-api，会查找 app.toml 和 app.{ENV}.toml）
/// 
/// 如果未设置上述环境变量，默认使用相对路径 "config/app"
/// 
/// 示例环境变量：
/// ```bash
/// # 方式1: 指定完整配置文件路径
/// export CONFIG_PATH=/etc/rust-api/production.toml
/// 
/// # 方式2: 指定配置文件目录
/// export CONFIG_DIR=/etc/rust-api
/// export ENV=production
/// 
/// # 方式3: 使用环境变量覆盖配置（使用双下划线分隔嵌套字段）
/// export APP__DATABASE__MASTER_URL="postgresql://user:pass@host:5432/db"
/// export APP__REDIS__URL="redis://host:6379"
/// export APP__SERVER__PORT=8080
/// 
/// # 方式4: 完全通过环境变量配置（不依赖配置文件）
/// export APP__DATABASE__MASTER_URL="postgresql://user:pass@host:5432/db"
/// export APP__DATABASE__MAX_CONNECTIONS=50
/// export APP__REDIS__URL="redis://host:6379"
/// export APP__REDIS__MAX_CONNECTIONS=10
/// export APP__SERVER__HOST="0.0.0.0"
/// export APP__SERVER__PORT=3000
/// export APP__LOGGING__LEVEL="info"
/// export APP__LOGGING__FORMAT="json"
/// ```
pub fn load_config() -> anyhow::Result<AppConfig> {
    let (base_config_path, env_config_path) = get_config_paths();
    
    // 记录尝试加载的配置文件路径（用于调试）
    if let Some(path) = &base_config_path {
        tracing::debug!("尝试加载配置文件: {}.toml", path);
    }
    if let Some(path) = &env_config_path {
        tracing::debug!("尝试加载环境配置文件: {}.toml", path);
    }
    
    let mut builder = Config::builder();
    
    // 添加基础配置文件
    if let Some(path) = &base_config_path {
        let file_path = format!("{}.toml", path);
        // 检查文件是否存在，提供更友好的错误信息
        if !PathBuf::from(&file_path).exists() {
            tracing::warn!("配置文件不存在: {} (工作目录: {:?})", file_path, env::current_dir());
        }
        builder = builder.add_source(File::with_name(path).required(false));
    }
    
    // 添加环境特定配置文件
    if let Some(path) = &env_config_path {
        let file_path = format!("{}.toml", path);
        if !PathBuf::from(&file_path).exists() {
            tracing::debug!("环境配置文件不存在: {} (这是正常的，如果不需要环境特定配置)", file_path);
        }
        builder = builder.add_source(File::with_name(path).required(false));
    }
    
    // 添加环境变量（优先级最高）
    // 使用双下划线作为分隔符，例如：APP__DATABASE__MASTER_URL
    builder = builder.add_source(
        Environment::with_prefix("APP")
            .prefix_separator("__")
            .separator("__")
            .list_separator(",")
            .try_parsing(true),
    );
    
    let config = builder.build()
        .map_err(|e| {
            anyhow::anyhow!(
                "配置加载失败: {}\n\
                提示：\n\
                1. 检查配置文件是否存在: {}\n\
                2. 或设置 CONFIG_PATH 环境变量指向配置文件\n\
                3. 或设置 CONFIG_DIR 环境变量指向配置目录\n\
                4. 或通过环境变量 APP__* 提供所有配置",
                e,
                base_config_path.as_ref().map(|p| format!("{}.toml", p)).unwrap_or_else(|| "未知".to_string())
            )
        })?;
    
    let app_config: AppConfig = config.try_deserialize()
        .map_err(|e| {
            anyhow::anyhow!(
                "配置反序列化失败: {}\n\
                可能的原因：\n\
                1. 配置文件格式错误（TOML 语法错误）\n\
                2. 缺少必需的配置字段\n\
                3. 配置字段类型不匹配\n\
                请检查配置文件: {}",
                e,
                base_config_path.as_ref().map(|p| format!("{}.toml", p)).unwrap_or_else(|| "未知".to_string())
            )
        })?;
    
    // 验证必需配置项
    if app_config.database.master_url.is_empty() {
        return Err(anyhow::anyhow!(
            "数据库连接字符串未配置。请通过以下方式之一配置：\n\
            1. 在配置文件中设置 database.master_url\n\
            2. 设置环境变量 APP__DATABASE__MASTER_URL\n\
            3. 设置 CONFIG_PATH 或 CONFIG_DIR 环境变量指向包含配置的文件"
        ));
    }
    
    if app_config.redis.url.is_empty() {
        return Err(anyhow::anyhow!(
            "Redis 连接字符串未配置。请通过以下方式之一配置：\n\
            1. 在配置文件中设置 redis.url\n\
            2. 设置环境变量 APP__REDIS__URL\n\
            3. 设置 CONFIG_PATH 或 CONFIG_DIR 环境变量指向包含配置的文件"
        ));
    }
    
    Ok(app_config)
}
