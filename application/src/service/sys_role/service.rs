use std::sync::Arc;
use shared::{Result, Pagination, PaginatedResponse};
use infrastructure::models::SysRole;
use shared::snowflake::generate_snowflake_id;
use infrastructure::{DieselSysRoleRepository, SysRoleRepository};
use super::super::base_service::{IBaseService, BaseService};

/// 创建系统角色命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysRoleCommand {
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub order_index: Option<i32>,
}

/// 更新系统角色命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct UpdateSysRoleCommand {
    #[serde(skip)]
    pub id: i64,
    pub title: Option<String>,
    pub description: Option<String>,
    pub order_index: Option<i32>,
}

/// 系统角色服务
/// 
/// 实现 `IBaseService` trait，提供缓存等通用能力
/// 
/// **注意**：此服务使用具体类型 `DieselSysRoleRepository` 而非 trait，
/// 这是为了展示 Service 调用 Repository 的另一种方式（不使用 trait）。
/// 与 `SysUserService` 使用 trait 的方式形成对比，供开发者参考。
pub struct SysRoleService {
    role_repo: Arc<DieselSysRoleRepository>,
    base_service: BaseService,
}

impl SysRoleService {
    pub fn new(role_repo: Arc<DieselSysRoleRepository>) -> Self {
        Self {
            role_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<infrastructure::CacheService> {
        self.base_service.get_cache()
    }
    
    /// 创建系统角色
    pub async fn create_role(&self, cmd: CreateSysRoleCommand) -> Result<i64> {
        // 检查角色编码是否已存在
        if self.role_repo.find_by_code(&cmd.code).await?.is_some() {
            return Err(shared::AppError::Business("角色编码已存在".to_string()));
        }
        
        // 生成ID
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        // 创建角色
        let mut role = SysRole {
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
            code: cmd.code,
            title: cmd.title,
            description: cmd.description,
            order_index: cmd.order_index,
        };
        
        // 保存角色
        self.role_repo.save(role).await?;
        
        Ok(id)
    }
    
    /// 更新系统角色
    pub async fn update_role(&self, cmd: UpdateSysRoleCommand) -> Result<()> {
        let mut role = self.role_repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("角色 {} 不存在", cmd.id)))?;
        
        // 更新字段
        if let Some(title) = cmd.title {
            role.title = title;
        }
        if let Some(description) = cmd.description {
            role.description = Some(description);
        }
        if let Some(order_index) = cmd.order_index {
            role.order_index = Some(order_index);
        }
        
        // 更新版本号和更新时间
        role.touch();
        
        // 保存更新
        self.role_repo.save(role).await?;
        
        Ok(())
    }
    
    /// 根据ID获取角色
    pub async fn get_role_by_id(&self, id: i64) -> Result<Option<SysRole>> {
        self.role_repo.find_by_id(id).await
    }
    
    /// 根据编码获取角色
    pub async fn get_role_by_code(&self, code: &str) -> Result<Option<SysRole>> {
        self.role_repo.find_by_code(code).await
    }
    
    /// 分页查询角色
    pub async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysRole>> {
        self.role_repo.find_page(pagination).await
    }
    
    /// 查询所有角色（不分页）
    pub async fn find_all(&self) -> Result<Vec<SysRole>> {
        self.role_repo.find_all().await
    }
    
    /// 软删除角色
    pub async fn delete_role(&self, id: i64) -> Result<()> {
        self.role_repo.soft_delete(id).await
    }
    
    /// 物理删除角色
    pub async fn physical_delete_role(&self, id: i64) -> Result<()> {
        self.role_repo.physical_delete(id).await
    }
    
    /// 批量删除角色
    /// 
    /// # Arguments
    /// * `ids` - 要删除的角色ID列表
    /// * `physical` - 是否物理删除（true=物理删除，false=软删除）
    pub async fn batch_delete_roles(&self, ids: Vec<i64>, physical: bool) -> Result<usize> {
        if physical {
            self.role_repo.batch_physical_delete(ids).await
        } else {
            self.role_repo.batch_soft_delete(ids).await
        }
    }
}

impl IBaseService for SysRoleService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
