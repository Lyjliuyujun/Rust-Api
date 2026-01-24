use std::sync::Arc;
use shared::Result;
use infrastructure::models::SysAttachment;
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysAttachmentRepository;
use super::super::base_service::{IBaseService, BaseService};

/// 创建附件命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysAttachmentCommand {
    pub name: String,
    pub path: String,
    pub ext: String,
    pub r#type: String,
    pub size: String,
    pub order_index: Option<i32>,
    pub tag: Option<String>,
}

/// 更新附件命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct UpdateSysAttachmentCommand {
    #[serde(skip)]
    pub id: i64,
    pub name: Option<String>,
    pub path: Option<String>,
    pub ext: Option<String>,
    pub r#type: Option<String>,
    pub size: Option<String>,
    pub order_index: Option<i32>,
    pub tag: Option<String>,
}

/// 附件服务
pub struct SysAttachmentService {
    attachment_repo: Arc<dyn SysAttachmentRepository>,
    base_service: BaseService,
}

impl SysAttachmentService {
    pub fn new(attachment_repo: Arc<dyn SysAttachmentRepository>) -> Self {
        Self {
            attachment_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 创建附件
    pub async fn create_attachment(&self, cmd: CreateSysAttachmentCommand) -> Result<i64> {
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        let attachment = SysAttachment {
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
            name: cmd.name,
            path: cmd.path,
            ext: cmd.ext,
            r#type: cmd.r#type,
            size: cmd.size,
            order_index: cmd.order_index.unwrap_or(0),
            tag: cmd.tag,
        };
        
        self.attachment_repo.save(attachment).await?;
        Ok(id)
    }
    
    /// 更新附件
    pub async fn update_attachment(&self, cmd: UpdateSysAttachmentCommand) -> Result<()> {
        let mut attachment = self.attachment_repo.find_by_id(cmd.id).await?
            .ok_or_else(|| shared::AppError::Business(format!("附件 {} 不存在", cmd.id)))?;
        
        if let Some(name) = cmd.name {
            attachment.name = name;
        }
        if let Some(path) = cmd.path {
            attachment.path = path;
        }
        if let Some(ext) = cmd.ext {
            attachment.ext = ext;
        }
        if let Some(r#type) = cmd.r#type {
            attachment.r#type = r#type;
        }
        if let Some(size) = cmd.size {
            attachment.size = size;
        }
        if cmd.order_index.is_some() {
            attachment.order_index = cmd.order_index.unwrap_or(0);
        }
        if cmd.tag.is_some() {
            attachment.tag = cmd.tag;
        }
        
        attachment.updated_time = Some(chrono::Utc::now());
        attachment.version += 1;
        
        self.attachment_repo.save(attachment).await?;
        Ok(())
    }
    
    /// 获取附件
    pub async fn get_attachment(&self, id: i64) -> Result<Option<SysAttachment>> {
        self.attachment_repo.find_by_id(id).await
    }
    
    /// 根据标签获取附件列表
    pub async fn get_attachments_by_tag(&self, tag: &str) -> Result<Vec<SysAttachment>> {
        self.attachment_repo.find_by_tag(tag).await
    }
    
    /// 查询所有附件（不分页）
    pub async fn find_all(&self) -> Result<Vec<SysAttachment>> {
        self.attachment_repo.find_all().await
    }
    
    /// 删除附件（软删除）
    pub async fn delete_attachment(&self, id: i64) -> Result<()> {
        self.attachment_repo.soft_delete(id).await
    }
    
    /// 物理删除附件
    pub async fn physical_delete_attachment(&self, id: i64) -> Result<()> {
        self.attachment_repo.physical_delete(id).await
    }
    
    /// 批量删除附件
    /// 
    /// # Arguments
    /// * `ids` - 要删除的附件ID列表
    /// * `physical` - 是否物理删除（true=物理删除，false=软删除）
    pub async fn batch_delete_attachments(&self, ids: Vec<i64>, physical: bool) -> Result<usize> {
        if physical {
            self.attachment_repo.batch_physical_delete(ids).await
        } else {
            self.attachment_repo.batch_soft_delete(ids).await
        }
    }
}

impl IBaseService for SysAttachmentService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
