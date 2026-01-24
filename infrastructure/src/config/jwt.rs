use serde::Deserialize;

/// JWT配置
#[derive(Debug, Deserialize, Clone)]
pub struct JwtConfig {
    #[serde(default = "default_enable")]
    pub enable: bool,
    
    /// 签发者
    #[serde(default = "default_issuer")]
    pub issuer: String,
    
    /// 受众
    #[serde(default = "default_audience")]
    pub audience: String,
    
    /// 安全密钥（至少32字节）
    #[serde(default = "default_security_key", alias = "securityKey")]
    pub security_key: String,
    
    /// Token过期时间（分钟）
    #[serde(default = "default_expires", alias = "expires")]
    pub expires: u64,
    
    /// 刷新Token过期时间（分钟）
    #[serde(default = "default_refresh_expires", alias = "refreshExpires")]
    pub refresh_expires: u64,
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            enable: default_enable(),
            issuer: default_issuer(),
            audience: default_audience(),
            security_key: default_security_key(),
            expires: default_expires(),
            refresh_expires: default_refresh_expires(),
        }
    }
}

fn default_enable() -> bool {
    true
}

fn default_issuer() -> String {
    "http://127.0.0.1:8888".to_string()
}

fn default_audience() -> String {
    "http://127.0.0.1:8888".to_string()
}

fn default_security_key() -> String {
    "thisisaverylongsecretkeythatisatleast32bytes".to_string()
}

fn default_expires() -> u64 {
    120 // 2小时
}

fn default_refresh_expires() -> u64 {
    10080 // 7天
}
