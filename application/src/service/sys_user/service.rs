use std::sync::Arc;
use shared::{Result, Pagination, PaginatedResponse};
use infrastructure::models::{SysUser, UserType};
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysUserRepository;
use shared::PasswordService;
use super::super::base_service::{IBaseService, BaseService};

/// 创建系统用户命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysUserCommand {
    pub username: String,
    pub password: String,
    pub name: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
    pub org_id: i64,
    pub nick_name: Option<String>,
    pub avatar: Option<String>,
    pub enabled: Option<bool>,
}

/// 更新系统用户命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct UpdateSysUserCommand {
    #[serde(skip)]
    pub id: i64,
    pub name: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
    pub org_id: Option<i64>,
    pub nick_name: Option<String>,
    pub avatar: Option<String>,
    pub enabled: Option<bool>,
}

/// 系统用户服务
/// 
/// 实现 `IBaseService` trait，提供缓存等通用能力
pub struct SysUserService {
    user_repo: Arc<dyn SysUserRepository>,
    password_service: Arc<dyn PasswordService>,
    base_service: BaseService,
}

impl SysUserService {
    pub fn new(
        user_repo: Arc<dyn SysUserRepository>,
        password_service: Arc<dyn PasswordService>,
    ) -> Self {
        Self {
            user_repo,
            password_service,
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<infrastructure::CacheService> {
        self.base_service.get_cache()
    }
    
    /// 创建系统用户
    pub async fn create_user(&self, cmd: CreateSysUserCommand) -> Result<i64> {
        // 检查用户名是否已存在
        if self.user_repo.find_by_username(&cmd.username).await?.is_some() {
            return Err(shared::AppError::Business("用户名已存在".to_string()));
        }
        
        // 哈希密码
        let password_hash = self.password_service
            .hash_password(&cmd.password)
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("密码哈希失败: {}", e)))?;
        
        // 生成ID
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        // 创建用户
        let mut user = SysUser {
            id,
            created_user_id: None,
            created_user_name: None,
            created_time: Some(chrono::Utc::now()),
            version: 1,
            is_deleted: false,
            owner_id: None,
            owner_org_id: None,
            updated_user_id: None,
            updated_user_name: None,
            updated_time: None,
            username: cmd.username,
            password: password_hash,
            name: cmd.name,
            mobile: cmd.mobile,
            email: cmd.email,
            org_id: cmd.org_id,
            nick_name: cmd.nick_name,
            avatar: cmd.avatar,
            status: None,
            user_type: UserType::DefaultUser as i32,
            enabled: cmd.enabled.unwrap_or(true),
        };
        
        // 保存用户
        self.user_repo.save(user).await?;
        
        Ok(id)
    }
    
    /// 更新系统用户
    pub async fn update_user(&self, cmd: UpdateSysUserCommand) -> Result<()> {
        let mut user = self.user_repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("用户 {} 不存在", cmd.id)))?;
        
        // 更新字段
        if let Some(name) = cmd.name {
            user.name = Some(name);
        }
        if let Some(mobile) = cmd.mobile {
            user.mobile = Some(mobile);
        }
        if let Some(email) = cmd.email {
            user.email = Some(email);
        }
        if let Some(org_id) = cmd.org_id {
            user.org_id = org_id;
        }
        if let Some(nick_name) = cmd.nick_name {
            user.nick_name = Some(nick_name);
        }
        if let Some(avatar) = cmd.avatar {
            user.avatar = Some(avatar);
        }
        if let Some(enabled) = cmd.enabled {
            user.enabled = enabled;
        }
        
        // 更新版本号和更新时间
        user.touch();
        
        // 保存更新
        self.user_repo.save(user).await?;
        
        Ok(())
    }
    
    /// 根据ID获取用户
    pub async fn get_user_by_id(&self, id: i64) -> Result<Option<SysUser>> {
        self.user_repo.find_by_id(id).await
    }
    
    /// 根据用户名获取用户
    pub async fn get_user_by_username(&self, username: &str) -> Result<Option<SysUser>> {
        self.user_repo.find_by_username(username).await
    }
    
    /// 分页查询用户
    pub async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysUser>> {
        self.user_repo.find_page(pagination).await
    }
    
    /// 查询所有用户（不分页）
    pub async fn find_all(&self) -> Result<Vec<SysUser>> {
        self.user_repo.find_all().await
    }
    
    /// 软删除用户
    pub async fn delete_user(&self, id: i64) -> Result<()> {
        self.user_repo.soft_delete(id).await
    }
    
    /// 物理删除用户
    pub async fn physical_delete_user(&self, id: i64) -> Result<()> {
        self.user_repo.physical_delete(id).await
    }
    
    /// 批量删除用户
    /// 
    /// # Arguments
    /// * `ids` - 要删除的用户ID列表
    /// * `physical` - 是否物理删除（true=物理删除，false=软删除）
    pub async fn batch_delete_users(&self, ids: Vec<i64>, physical: bool) -> Result<usize> {
        if physical {
            self.user_repo.batch_physical_delete(ids).await
        } else {
            self.user_repo.batch_soft_delete(ids).await
        }
    }
    
    /// 验证用户密码
    pub async fn verify_password(&self, username: &str, password: &str) -> Result<Option<SysUser>> {
        let user = self.user_repo.find_by_username(username).await?;
        
        if let Some(user) = user {
            let is_valid = self.password_service
                .verify_password(password, &user.password)
                .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("密码验证失败: {}", e)))?;
            
            if is_valid {
                return Ok(Some(user));
            }
        }
        
        Ok(None)
    }
}

impl IBaseService for SysUserService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
