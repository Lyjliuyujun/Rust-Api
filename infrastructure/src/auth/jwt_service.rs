//! JWT 服务实现

use jsonwebtoken::{encode, decode, Header, Algorithm, EncodingKey, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use chrono::{Utc, Duration};
use crate::config::JwtConfig;

/// JWT Claims（Token 载荷）
#[derive(Debug, Serialize, Deserialize)]
pub struct JwtClaims {
    /// 用户ID（subject）
    pub sub: String,
    /// 用户名
    pub username: String,
    /// 用户姓名
    pub name: Option<String>,
    /// 用户类型
    pub user_type: i32,
    /// 角色列表
    pub roles: Vec<String>,
    /// 签发时间（秒）
    pub iat: i64,
    /// 过期时间（秒）
    pub exp: i64,
    /// 刷新Token过期时间（秒）
    pub refresh_exp: i64,
}

/// JWT 服务
pub struct JwtService {
    config: JwtConfig,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtService {
    /// 创建 JWT 服务实例
    pub fn new(config: JwtConfig) -> anyhow::Result<Self> {
        let encoding_key = EncodingKey::from_secret(config.security_key.as_ref());
        let decoding_key = DecodingKey::from_secret(config.security_key.as_ref());
        
        Ok(Self {
            config,
            encoding_key,
            decoding_key,
        })
    }
    
    /// 生成 Access Token
    pub fn generate_access_token(
        &self,
        user_id: i64,
        username: &str,
        name: Option<&str>,
        user_type: i32,
        roles: Vec<String>,
    ) -> anyhow::Result<String> {
        let now = Utc::now();
        let exp = now + Duration::minutes(self.config.expires as i64);
        let refresh_exp = now + Duration::minutes(self.config.refresh_expires as i64);
        
        let claims = JwtClaims {
            sub: user_id.to_string(),
            username: username.to_string(),
            name: name.map(|s| s.to_string()),
            user_type,
            roles,
            iat: now.timestamp(),
            exp: exp.timestamp(),
            refresh_exp: refresh_exp.timestamp(),
        };
        
        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &self.encoding_key,
        )
        .map_err(|e| anyhow::anyhow!("生成 Access Token 失败: {}", e))
    }
    
    /// 生成 Refresh Token
    pub fn generate_refresh_token(
        &self,
        user_id: i64,
        username: &str,
    ) -> anyhow::Result<String> {
        let now = Utc::now();
        let exp = now + Duration::minutes(self.config.refresh_expires as i64);
        
        let claims = JwtClaims {
            sub: user_id.to_string(),
            username: username.to_string(),
            name: None,
            user_type: 0,
            roles: vec![],
            iat: now.timestamp(),
            exp: exp.timestamp(),
            refresh_exp: exp.timestamp(),
        };
        
        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &self.encoding_key,
        )
        .map_err(|e| anyhow::anyhow!("生成 Refresh Token 失败: {}", e))
    }
    
    /// 验证 Token
    pub fn verify_token(&self, token: &str) -> anyhow::Result<JwtClaims> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[&self.config.issuer]);
        validation.set_audience(&[&self.config.audience]);
        
        let token_data = decode::<JwtClaims>(token, &self.decoding_key, &validation)
            .map_err(|e| anyhow::anyhow!("Token 验证失败: {}", e))?;
        
        Ok(token_data.claims)
    }
    
    /// 从 Token 中提取用户ID
    pub fn extract_user_id(&self, token: &str) -> anyhow::Result<i64> {
        let claims = self.verify_token(token)?;
        claims.sub.parse::<i64>()
            .map_err(|e| anyhow::anyhow!("解析用户ID失败: {}", e))
    }
}
