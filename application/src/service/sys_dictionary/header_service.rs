use std::sync::Arc;
use shared::Result;
use infrastructure::models::SysDictionaryHeader;
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysDictionaryHeaderRepository;
use super::super::base_service::{IBaseService, BaseService};

/// 创建数据字典分类命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysDictionaryHeaderCommand {
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub order_index: Option<i32>,
    pub ex1: Option<String>,
    pub ex2: Option<String>,
    pub ex3: Option<String>,
    pub ex4: Option<String>,
    pub ex5: Option<String>,
}

/// 更新数据字典分类命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct UpdateSysDictionaryHeaderCommand {
    #[serde(skip)]
    pub id: i64,
    pub code: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub order_index: Option<i32>,
    pub ex1: Option<String>,
    pub ex2: Option<String>,
    pub ex3: Option<String>,
    pub ex4: Option<String>,
    pub ex5: Option<String>,
}

/// 数据字典分类服务
pub struct SysDictionaryHeaderService {
    header_repo: Arc<dyn SysDictionaryHeaderRepository>,
    base_service: BaseService,
}

impl SysDictionaryHeaderService {
    pub fn new(header_repo: Arc<dyn SysDictionaryHeaderRepository>) -> Self {
        Self {
            header_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 创建数据字典分类
    pub async fn create_header(&self, cmd: CreateSysDictionaryHeaderCommand) -> Result<i64> {
        // 检查编码是否已存在
        if self.header_repo.find_by_code(&cmd.code).await?.is_some() {
            return Err(shared::AppError::Business(format!("字典编码 {} 已存在", cmd.code)));
        }
        
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        let header = SysDictionaryHeader {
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
            ex1: cmd.ex1,
            ex2: cmd.ex2,
            ex3: cmd.ex3,
            ex4: cmd.ex4,
            ex5: cmd.ex5,
        };
        
        self.header_repo.save(header).await?;
        Ok(id)
    }
    
    /// 更新数据字典分类
    pub async fn update_header(&self, cmd: UpdateSysDictionaryHeaderCommand) -> Result<()> {
        let mut header = self.header_repo.find_by_id(cmd.id).await?
            .ok_or_else(|| shared::AppError::Business(format!("数据字典分类 {} 不存在", cmd.id)))?;
        
        if let Some(code) = cmd.code {
            header.code = code;
        }
        if let Some(title) = cmd.title {
            header.title = title;
        }
        if cmd.description.is_some() {
            header.description = cmd.description;
        }
        if cmd.order_index.is_some() {
            header.order_index = cmd.order_index;
        }
        if cmd.ex1.is_some() {
            header.ex1 = cmd.ex1;
        }
        if cmd.ex2.is_some() {
            header.ex2 = cmd.ex2;
        }
        if cmd.ex3.is_some() {
            header.ex3 = cmd.ex3;
        }
        if cmd.ex4.is_some() {
            header.ex4 = cmd.ex4;
        }
        if cmd.ex5.is_some() {
            header.ex5 = cmd.ex5;
        }
        
        header.updated_time = Some(chrono::Utc::now());
        header.version += 1;
        
        self.header_repo.save(header).await?;
        Ok(())
    }
    
    /// 获取数据字典分类
    pub async fn get_header(&self, id: i64) -> Result<Option<SysDictionaryHeader>> {
        self.header_repo.find_by_id(id).await
    }
    
    /// 根据编码获取数据字典分类
    pub async fn get_header_by_code(&self, code: &str) -> Result<Option<SysDictionaryHeader>> {
        self.header_repo.find_by_code(code).await
    }
    
    /// 查询所有数据字典分类（不分页）
    pub async fn find_all(&self) -> Result<Vec<SysDictionaryHeader>> {
        self.header_repo.find_all().await
    }
    
    /// 删除数据字典分类（软删除）
    pub async fn delete_header(&self, id: i64) -> Result<()> {
        self.header_repo.soft_delete(id).await
    }
    
    /// 物理删除数据字典分类
    pub async fn physical_delete_header(&self, id: i64) -> Result<()> {
        self.header_repo.physical_delete(id).await
    }
    
    /// 批量删除数据字典分类
    /// 
    /// # Arguments
    /// * `ids` - 要删除的分类ID列表
    /// * `physical` - 是否物理删除（true=物理删除，false=软删除）
    pub async fn batch_delete_headers(&self, ids: Vec<i64>, physical: bool) -> Result<usize> {
        if physical {
            self.header_repo.batch_physical_delete(ids).await
        } else {
            self.header_repo.batch_soft_delete(ids).await
        }
    }
}

impl IBaseService for SysDictionaryHeaderService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
