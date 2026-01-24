use std::sync::Arc;
use shared::Result;
use infrastructure::models::SysDictionaryEntry;
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysDictionaryEntryRepository;
use super::super::base_service::{IBaseService, BaseService};

/// 创建数据字典明细命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysDictionaryEntryCommand {
    pub dictionary_header_id: i64,
    pub parent_id: Option<i64>,
    pub title: String,
    pub code: String,
    pub description: Option<String>,
    pub order_index: Option<i32>,
    pub ex1: Option<String>,
    pub ex2: Option<String>,
    pub ex3: Option<String>,
    pub ex4: Option<String>,
    pub ex5: Option<String>,
}

/// 更新数据字典明细命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct UpdateSysDictionaryEntryCommand {
    #[serde(skip)]
    pub id: i64,
    pub parent_id: Option<i64>,
    pub title: Option<String>,
    pub code: Option<String>,
    pub description: Option<String>,
    pub order_index: Option<i32>,
    pub ex1: Option<String>,
    pub ex2: Option<String>,
    pub ex3: Option<String>,
    pub ex4: Option<String>,
    pub ex5: Option<String>,
}

/// 数据字典明细服务
pub struct SysDictionaryEntryService {
    entry_repo: Arc<dyn SysDictionaryEntryRepository>,
    base_service: BaseService,
}

impl SysDictionaryEntryService {
    pub fn new(entry_repo: Arc<dyn SysDictionaryEntryRepository>) -> Self {
        Self {
            entry_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 创建数据字典明细
    pub async fn create_entry(&self, cmd: CreateSysDictionaryEntryCommand) -> Result<i64> {
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        let entry = SysDictionaryEntry {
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
            dictionary_header_id: cmd.dictionary_header_id,
            parent_id: cmd.parent_id,
            title: cmd.title,
            code: cmd.code,
            description: cmd.description,
            order_index: cmd.order_index,
            ex1: cmd.ex1,
            ex2: cmd.ex2,
            ex3: cmd.ex3,
            ex4: cmd.ex4,
            ex5: cmd.ex5,
        };
        
        self.entry_repo.save(entry).await?;
        Ok(id)
    }
    
    /// 更新数据字典明细
    pub async fn update_entry(&self, cmd: UpdateSysDictionaryEntryCommand) -> Result<()> {
        let mut entry = self.entry_repo.find_by_id(cmd.id).await?
            .ok_or_else(|| shared::AppError::Business(format!("数据字典明细 {} 不存在", cmd.id)))?;
        
        if cmd.parent_id.is_some() {
            entry.parent_id = cmd.parent_id;
        }
        if let Some(title) = cmd.title {
            entry.title = title;
        }
        if let Some(code) = cmd.code {
            entry.code = code;
        }
        if cmd.description.is_some() {
            entry.description = cmd.description;
        }
        if cmd.order_index.is_some() {
            entry.order_index = cmd.order_index;
        }
        if cmd.ex1.is_some() {
            entry.ex1 = cmd.ex1;
        }
        if cmd.ex2.is_some() {
            entry.ex2 = cmd.ex2;
        }
        if cmd.ex3.is_some() {
            entry.ex3 = cmd.ex3;
        }
        if cmd.ex4.is_some() {
            entry.ex4 = cmd.ex4;
        }
        if cmd.ex5.is_some() {
            entry.ex5 = cmd.ex5;
        }
        
        entry.updated_time = Some(chrono::Utc::now());
        entry.version += 1;
        
        self.entry_repo.save(entry).await?;
        Ok(())
    }
    
    /// 获取数据字典明细
    pub async fn get_entry(&self, id: i64) -> Result<Option<SysDictionaryEntry>> {
        self.entry_repo.find_by_id(id).await
    }
    
    /// 根据字典分类ID获取明细列表
    pub async fn get_entries_by_header_id(&self, header_id: i64) -> Result<Vec<SysDictionaryEntry>> {
        self.entry_repo.find_by_header_id(header_id).await
    }
    
    /// 根据父级ID获取明细列表
    pub async fn get_entries_by_parent_id(&self, parent_id: Option<i64>) -> Result<Vec<SysDictionaryEntry>> {
        self.entry_repo.find_by_parent_id(parent_id).await
    }
    
    /// 查询所有数据字典明细（不分页）
    pub async fn find_all(&self) -> Result<Vec<SysDictionaryEntry>> {
        self.entry_repo.find_all().await
    }
    
    /// 删除数据字典明细（软删除）
    pub async fn delete_entry(&self, id: i64) -> Result<()> {
        self.entry_repo.soft_delete(id).await
    }
    
    /// 物理删除数据字典明细
    pub async fn physical_delete_entry(&self, id: i64) -> Result<()> {
        self.entry_repo.physical_delete(id).await
    }
    
    /// 批量删除数据字典明细
    /// 
    /// # Arguments
    /// * `ids` - 要删除的明细ID列表
    /// * `physical` - 是否物理删除（true=物理删除，false=软删除）
    pub async fn batch_delete_entries(&self, ids: Vec<i64>, physical: bool) -> Result<usize> {
        if physical {
            self.entry_repo.batch_physical_delete(ids).await
        } else {
            self.entry_repo.batch_soft_delete(ids).await
        }
    }
}

impl IBaseService for SysDictionaryEntryService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
