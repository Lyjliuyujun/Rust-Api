use serde::Deserialize;

/// Redis配置
#[derive(Debug, Deserialize, Clone)]
pub struct RedisConfig {
    pub url: String,
    pub max_connections: u32,
}

impl Default for RedisConfig {
    fn default() -> Self {
        Self {
            url: String::new(), // 必须从配置文件或环境变量读取
            max_connections: 10,
        }
    }
}
