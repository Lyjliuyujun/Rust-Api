use std::sync::Arc;
use shared::{Result, Pagination, PaginatedResponse};
use infrastructure::models::{SysApi, ApiMatchMode};
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysApiRepository;
use super::super::base_service::{IBaseService, BaseService};

/// 创建系统API命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysApiCommand {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub path: String,
    pub method: Option<String>,
    pub match_mode: Option<i32>,
    pub status: Option<i32>,
    pub is_public: Option<bool>,
    pub order_index: Option<i32>,
}

/// 更新系统API命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct UpdateSysApiCommand {
    #[serde(skip)]
    pub id: i64,
    pub code: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub path: Option<String>,
    pub method: Option<String>,
    pub match_mode: Option<i32>,
    pub status: Option<i32>,
    pub is_public: Option<bool>,
    pub order_index: Option<i32>,
}

/// 系统API服务
/// 
/// 实现 `IBaseService` trait，提供缓存等通用能力
pub struct SysApiService {
    api_repo: Arc<dyn SysApiRepository>,
    base_service: BaseService,
}

impl SysApiService {
    pub fn new(api_repo: Arc<dyn SysApiRepository>) -> Self {
        Self {
            api_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<infrastructure::CacheService> {
        self.base_service.get_cache()
    }
    
    /// 创建系统API
    pub async fn create_api(&self, cmd: CreateSysApiCommand) -> Result<i64> {
        // 检查编码是否已存在
        if self.api_repo.find_by_code(&cmd.code).await?.is_some() {
            return Err(shared::AppError::Business(format!("API编码 {} 已存在", cmd.code)));
        }
        
        // 生成ID
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        // 创建API
        let mut api = SysApi {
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
            name: cmd.name,
            description: cmd.description,
            path: cmd.path,
            method: cmd.method.unwrap_or_else(|| "GET".to_string()),
            match_mode: cmd.match_mode.unwrap_or(ApiMatchMode::Exact as i32),
            status: cmd.status.unwrap_or(1),
            is_public: cmd.is_public.unwrap_or(false),
            order_index: cmd.order_index.unwrap_or(0),
        };
        
        // 保存API
        self.api_repo.save(api).await?;
        
        Ok(id)
    }
    
    /// 更新系统API
    pub async fn update_api(&self, cmd: UpdateSysApiCommand) -> Result<()> {
        let mut api = self.api_repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("API {} 不存在", cmd.id)))?;
        
        // 更新字段
        if let Some(code) = cmd.code {
            // 检查编码是否已被其他API使用
            if let Some(existing) = self.api_repo.find_by_code(&code).await? {
                if existing.id != cmd.id {
                    return Err(shared::AppError::Business(format!("API编码 {} 已被使用", code)));
                }
            }
            api.code = code;
        }
        if let Some(name) = cmd.name {
            api.name = name;
        }
        if let Some(description) = cmd.description {
            api.description = Some(description);
        }
        if let Some(path) = cmd.path {
            api.path = path;
        }
        if let Some(method) = cmd.method {
            api.method = method;
        }
        if let Some(match_mode) = cmd.match_mode {
            api.match_mode = match_mode;
        }
        if let Some(status) = cmd.status {
            api.status = status;
        }
        if let Some(is_public) = cmd.is_public {
            api.is_public = is_public;
        }
        if let Some(order_index) = cmd.order_index {
            api.order_index = order_index;
        }
        
        // 更新版本号和更新时间
        api.touch();
        
        // 保存更新
        self.api_repo.save(api).await?;
        
        Ok(())
    }
    
    /// 根据ID获取API
    pub async fn get_api_by_id(&self, id: i64) -> Result<Option<SysApi>> {
        self.api_repo.find_by_id(id).await
    }
    
    /// 根据编码获取API
    pub async fn get_api_by_code(&self, code: &str) -> Result<Option<SysApi>> {
        self.api_repo.find_by_code(code).await
    }
    
    /// 根据路径和方法获取API列表
    pub async fn get_apis_by_path_and_method(&self, path: &str, method: &str) -> Result<Vec<SysApi>> {
        self.api_repo.find_by_path_and_method(path, method).await
    }
    
    /// 分页查询API
    pub async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysApi>> {
        self.api_repo.find_page(pagination).await
    }
    
    /// 查询所有API（不分页）
    pub async fn find_all(&self) -> Result<Vec<SysApi>> {
        self.api_repo.find_all().await
    }
    
    /// 软删除API
    pub async fn delete_api(&self, id: i64) -> Result<()> {
        self.api_repo.soft_delete(id).await
    }
    
    /// 物理删除API
    pub async fn physical_delete_api(&self, id: i64) -> Result<()> {
        self.api_repo.physical_delete(id).await
    }
    
    /// 批量删除API
    /// 
    /// # Arguments
    /// * `ids` - 要删除的API ID列表
    /// * `physical` - 是否物理删除（true=物理删除，false=软删除）
    pub async fn batch_delete_apis(&self, ids: Vec<i64>, physical: bool) -> Result<usize> {
        if physical {
            self.api_repo.batch_physical_delete(ids).await
        } else {
            self.api_repo.batch_soft_delete(ids).await
        }
    }
}

impl IBaseService for SysApiService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
