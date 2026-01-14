use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::phc::PasswordHash;
use shared::{Result, PasswordService as PasswordServiceTrait};

/// 密码服务实现（基于argon2）
pub struct Argon2PasswordService {
    argon2: Argon2<'static>,
}

impl Argon2PasswordService {
    pub fn new() -> Self {
        Self {
            argon2: Argon2::default(),
        }
    }
}

impl PasswordServiceTrait for Argon2PasswordService {
    fn hash_password(&self, password: &str) -> Result<String> {
        // hash_password generates salt internally in the new API
        let password_hash = self.argon2
            .hash_password(password.as_bytes())
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("密码哈希失败: {}", e)))?;
        Ok(password_hash.to_string())
    }
    
    fn verify_password(&self, password: &str, hash: &str) -> Result<bool> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("密码哈希解析失败: {}", e)))?;
        Ok(self.argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok())
    }
}

impl Default for Argon2PasswordService {
    fn default() -> Self {
        Self::new()
    }
}

// 为了向后兼容，保留PasswordService别名
pub type PasswordService = Argon2PasswordService;
