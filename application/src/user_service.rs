use std::sync::Arc;
use shared::{Result, UserId, PasswordService};
use domain::User;
use super::repository::UserRepository;

/// 创建用户命令
#[derive(Debug, serde::Deserialize)]
pub struct CreateUserCommand {
    pub username: String,
    pub email: String,
    pub password: String,
}

/// 用户服务
pub struct UserService {
    user_repo: Arc<dyn UserRepository>,
    password_service: Arc<dyn PasswordService>,
}

impl UserService {
    pub fn new(user_repo: Arc<dyn UserRepository>, password_service: Arc<dyn PasswordService>) -> Self {
        Self {
            user_repo,
            password_service,
        }
    }
    
    /// 创建用户
    pub async fn create_user(&self, cmd: CreateUserCommand) -> Result<UserId> {
        // 检查用户名是否已存在
        if self.user_repo.find_by_username(&cmd.username).await?.is_some() {
            return Err(shared::AppError::Business("用户名已存在".to_string()));
        }
        
        // 哈希密码
        let password_hash = self.password_service
            .hash_password(&cmd.password)
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("密码哈希失败: {}", e)))?;
        
        // 创建用户
        let user = User::new(cmd.username, cmd.email, password_hash);
        let user_id = user.id;
        
        // 保存用户
        self.user_repo.save(user).await?;
        
        Ok(user_id)
    }
    
    /// 根据ID获取用户
    pub async fn get_user_by_id(&self, id: UserId) -> Result<Option<User>> {
        self.user_repo.find_by_id(id).await
    }
    
    /// 验证用户密码
    pub async fn verify_password(&self, username: &str, password: &str) -> Result<Option<User>> {
        let user = self.user_repo.find_by_username(username).await?;
        
        if let Some(user) = user {
            let is_valid = self.password_service
                .verify_password(password, &user.password_hash)
                .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("密码验证失败: {}", e)))?;
            
            if is_valid {
                return Ok(Some(user));
            }
        }
        
        Ok(None)
    }
}
