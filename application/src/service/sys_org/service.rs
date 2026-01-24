use std::sync::Arc;
use shared::{Result, Pagination, PaginatedResponse};
use infrastructure::models::{SysOrg, OrgType};
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysOrgRepository;
use super::super::base_service::{IBaseService, BaseService};

/// 创建系统组织命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysOrgCommand {
    pub parent_id: Option<i64>,
    pub title: String,
    pub code: Option<String>,
    pub order_index: Option<i32>,
    pub description: Option<String>,
    pub opened: Option<bool>,
    pub org_type: Option<i32>,
    pub status: Option<i32>,
}

/// 更新系统组织命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct UpdateSysOrgCommand {
    #[serde(skip)]
    pub id: i64,
    pub parent_id: Option<i64>,
    pub title: Option<String>,
    pub code: Option<String>,
    pub order_index: Option<i32>,
    pub description: Option<String>,
    pub opened: Option<bool>,
    pub org_type: Option<i32>,
    pub status: Option<i32>,
}

/// 系统组织服务
/// 
/// 实现 `IBaseService` trait，提供缓存等通用能力
pub struct SysOrgService {
    org_repo: Arc<dyn SysOrgRepository>,
    base_service: BaseService,
}

impl SysOrgService {
    pub fn new(org_repo: Arc<dyn SysOrgRepository>) -> Self {
        Self {
            org_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<infrastructure::CacheService> {
        self.base_service.get_cache()
    }
    
    /// 创建系统组织
    pub async fn create_org(&self, cmd: CreateSysOrgCommand) -> Result<i64> {
        // 如果提供了编码，检查编码是否已存在
        if let Some(ref code) = cmd.code {
            if self.org_repo.find_by_code(code).await?.is_some() {
                return Err(shared::AppError::Business(format!("组织编码 {} 已存在", code)));
            }
        }
        
        // 生成ID
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        // 创建组织
        let mut org = SysOrg {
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
            parent_id: cmd.parent_id,
            title: cmd.title,
            code: cmd.code,
            order_index: cmd.order_index,
            description: cmd.description,
            opened: cmd.opened,
            org_type: cmd.org_type.unwrap_or(OrgType::Department as i32),
            status: cmd.status.unwrap_or(1),
        };
        
        // 保存组织
        self.org_repo.save(org).await?;
        
        Ok(id)
    }
    
    /// 更新系统组织
    pub async fn update_org(&self, cmd: UpdateSysOrgCommand) -> Result<()> {
        let mut org = self.org_repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("组织 {} 不存在", cmd.id)))?;
        
        // 更新字段
        if let Some(parent_id) = cmd.parent_id {
            org.parent_id = Some(parent_id);
        }
        if let Some(title) = cmd.title {
            org.title = title;
        }
        if let Some(code) = cmd.code {
            // 检查编码是否已被其他组织使用
            if let Some(existing) = self.org_repo.find_by_code(&code).await? {
                if existing.id != cmd.id {
                    return Err(shared::AppError::Business(format!("组织编码 {} 已被使用", code)));
                }
            }
            org.code = Some(code);
        }
        if let Some(order_index) = cmd.order_index {
            org.order_index = Some(order_index);
        }
        if let Some(description) = cmd.description {
            org.description = Some(description);
        }
        if let Some(opened) = cmd.opened {
            org.opened = Some(opened);
        }
        if let Some(org_type) = cmd.org_type {
            org.org_type = org_type;
        }
        if let Some(status) = cmd.status {
            org.status = status;
        }
        
        // 更新版本号和更新时间
        org.touch();
        
        // 保存更新
        self.org_repo.save(org).await?;
        
        Ok(())
    }
    
    /// 根据ID获取组织
    pub async fn get_org_by_id(&self, id: i64) -> Result<Option<SysOrg>> {
        self.org_repo.find_by_id(id).await
    }
    
    /// 根据编码获取组织
    pub async fn get_org_by_code(&self, code: &str) -> Result<Option<SysOrg>> {
        self.org_repo.find_by_code(code).await
    }
    
    /// 根据父级ID获取子组织列表
    pub async fn get_orgs_by_parent_id(&self, parent_id: Option<i64>) -> Result<Vec<SysOrg>> {
        self.org_repo.find_by_parent_id(parent_id).await
    }
    
    /// 分页查询组织
    pub async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysOrg>> {
        self.org_repo.find_page(pagination).await
    }
    
    /// 查询所有组织（不分页）
    pub async fn find_all(&self) -> Result<Vec<SysOrg>> {
        self.org_repo.find_all().await
    }
    
    /// 软删除组织
    pub async fn delete_org(&self, id: i64) -> Result<()> {
        self.org_repo.soft_delete(id).await
    }
    
    /// 物理删除组织
    pub async fn physical_delete_org(&self, id: i64) -> Result<()> {
        self.org_repo.physical_delete(id).await
    }
    
    /// 批量删除组织
    /// 
    /// # Arguments
    /// * `ids` - 要删除的组织ID列表
    /// * `physical` - 是否物理删除（true=物理删除，false=软删除）
    pub async fn batch_delete_orgs(&self, ids: Vec<i64>, physical: bool) -> Result<usize> {
        if physical {
            self.org_repo.batch_physical_delete(ids).await
        } else {
            self.org_repo.batch_soft_delete(ids).await
        }
    }
}

impl IBaseService for SysOrgService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
