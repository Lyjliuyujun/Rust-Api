use serde::Deserialize;

/// Swagger配置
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
