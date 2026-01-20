use serde::Deserialize;

/// 数据库配置
#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub master_url: String,
    #[serde(default)]
    pub slave_urls: Vec<String>,
    pub max_connections: u32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            master_url: String::new(), // 必须从配置文件或环境变量读取
            slave_urls: vec![],
            max_connections: 50,
        }
    }
}
