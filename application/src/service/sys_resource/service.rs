use std::sync::Arc;
use shared::{Result, Pagination, PaginatedResponse};
use infrastructure::models::{SysResource, ResourceType};
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysResourceRepository;
use super::super::base_service::{IBaseService, BaseService};

/// 创建系统资源命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysResourceCommand {
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub resource_type: Option<i32>,
    pub parent_id: Option<i64>,
    pub opened: Option<bool>,
    pub path: Option<String>,
    pub link: Option<String>,
    pub view_cache: Option<bool>,
    pub icon: Option<String>,
    pub icon_type: Option<i32>,
    pub icon_color: Option<String>,
    pub icon_background: Option<String>,
    pub icon_padding: Option<String>,
    pub icon_size: Option<String>,
    pub hide_label: Option<bool>,
    pub disable_drag: Option<bool>,
    pub order_index: Option<i32>,
    pub is_hidden: Option<bool>,
    pub new_window: Option<bool>,
    pub show_in_dock: Option<bool>,
    pub dock_group: Option<String>,
    pub desktop_group: Option<String>,
    pub desktop_order: Option<i32>,
}

/// 更新系统资源命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct UpdateSysResourceCommand {
    #[serde(skip)]
    pub id: i64,
    pub code: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub resource_type: Option<i32>,
    pub parent_id: Option<i64>,
    pub opened: Option<bool>,
    pub path: Option<String>,
    pub link: Option<String>,
    pub view_cache: Option<bool>,
    pub icon: Option<String>,
    pub icon_type: Option<i32>,
    pub icon_color: Option<String>,
    pub icon_background: Option<String>,
    pub icon_padding: Option<String>,
    pub icon_size: Option<String>,
    pub hide_label: Option<bool>,
    pub disable_drag: Option<bool>,
    pub order_index: Option<i32>,
    pub is_hidden: Option<bool>,
    pub new_window: Option<bool>,
    pub show_in_dock: Option<bool>,
    pub dock_group: Option<String>,
    pub desktop_group: Option<String>,
    pub desktop_order: Option<i32>,
}

/// 系统资源服务
/// 
/// 实现 `IBaseService` trait，提供缓存等通用能力
pub struct SysResourceService {
    resource_repo: Arc<dyn SysResourceRepository>,
    base_service: BaseService,
}

impl SysResourceService {
    pub fn new(resource_repo: Arc<dyn SysResourceRepository>) -> Self {
        Self {
            resource_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<infrastructure::CacheService> {
        self.base_service.get_cache()
    }
    
    /// 创建系统资源
    pub async fn create_resource(&self, cmd: CreateSysResourceCommand) -> Result<i64> {
        // 检查编码是否已存在
        if self.resource_repo.find_by_code(&cmd.code).await?.is_some() {
            return Err(shared::AppError::Business(format!("资源编码 {} 已存在", cmd.code)));
        }
        
        // 生成ID
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        // 创建资源
        let mut resource = SysResource {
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
            resource_type: cmd.resource_type.unwrap_or(ResourceType::Group as i32),
            parent_id: cmd.parent_id,
            opened: cmd.opened,
            path: cmd.path,
            link: cmd.link,
            view_cache: cmd.view_cache.unwrap_or(false),
            icon: cmd.icon,
            icon_type: cmd.icon_type.unwrap_or(0),
            icon_color: cmd.icon_color,
            icon_background: cmd.icon_background,
            icon_padding: cmd.icon_padding,
            icon_size: cmd.icon_size.or(Some("1x1".to_string())),
            hide_label: cmd.hide_label.unwrap_or(false),
            disable_drag: cmd.disable_drag.unwrap_or(false),
            order_index: cmd.order_index.or(Some(0)),
            is_hidden: cmd.is_hidden.unwrap_or(false),
            new_window: cmd.new_window.unwrap_or(false),
            show_in_dock: cmd.show_in_dock.unwrap_or(false),
            dock_group: cmd.dock_group.or(Some("default".to_string())),
            desktop_group: cmd.desktop_group.or(Some("default".to_string())),
            desktop_order: cmd.desktop_order.or(Some(0)),
        };
        
        // 保存资源
        self.resource_repo.save(resource).await?;
        
        Ok(id)
    }
    
    /// 更新系统资源
    pub async fn update_resource(&self, cmd: UpdateSysResourceCommand) -> Result<()> {
        let mut resource = self.resource_repo
            .find_by_id(cmd.id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("资源 {} 不存在", cmd.id)))?;
        
        // 更新字段
        if let Some(code) = cmd.code {
            // 检查编码是否已被其他资源使用
            if let Some(existing) = self.resource_repo.find_by_code(&code).await? {
                if existing.id != cmd.id {
                    return Err(shared::AppError::Business(format!("资源编码 {} 已被使用", code)));
                }
            }
            resource.code = code;
        }
        if let Some(title) = cmd.title {
            resource.title = title;
        }
        if let Some(description) = cmd.description {
            resource.description = Some(description);
        }
        if let Some(resource_type) = cmd.resource_type {
            resource.resource_type = resource_type;
        }
        if let Some(parent_id) = cmd.parent_id {
            resource.parent_id = Some(parent_id);
        }
        if let Some(opened) = cmd.opened {
            resource.opened = Some(opened);
        }
        if let Some(path) = cmd.path {
            resource.path = Some(path);
        }
        if let Some(link) = cmd.link {
            resource.link = Some(link);
        }
        if let Some(view_cache) = cmd.view_cache {
            resource.view_cache = view_cache;
        }
        if let Some(icon) = cmd.icon {
            resource.icon = Some(icon);
        }
        if let Some(icon_type) = cmd.icon_type {
            resource.icon_type = icon_type;
        }
        if let Some(icon_color) = cmd.icon_color {
            resource.icon_color = Some(icon_color);
        }
        if let Some(icon_background) = cmd.icon_background {
            resource.icon_background = Some(icon_background);
        }
        if let Some(icon_padding) = cmd.icon_padding {
            resource.icon_padding = Some(icon_padding);
        }
        if let Some(icon_size) = cmd.icon_size {
            resource.icon_size = Some(icon_size);
        }
        if let Some(hide_label) = cmd.hide_label {
            resource.hide_label = hide_label;
        }
        if let Some(disable_drag) = cmd.disable_drag {
            resource.disable_drag = disable_drag;
        }
        if let Some(order_index) = cmd.order_index {
            resource.order_index = Some(order_index);
        }
        if let Some(is_hidden) = cmd.is_hidden {
            resource.is_hidden = is_hidden;
        }
        if let Some(new_window) = cmd.new_window {
            resource.new_window = new_window;
        }
        if let Some(show_in_dock) = cmd.show_in_dock {
            resource.show_in_dock = show_in_dock;
        }
        if let Some(dock_group) = cmd.dock_group {
            resource.dock_group = Some(dock_group);
        }
        if let Some(desktop_group) = cmd.desktop_group {
            resource.desktop_group = Some(desktop_group);
        }
        if let Some(desktop_order) = cmd.desktop_order {
            resource.desktop_order = Some(desktop_order);
        }
        
        // 更新版本号和更新时间
        resource.touch();
        
        // 保存更新
        self.resource_repo.save(resource).await?;
        
        Ok(())
    }
    
    /// 根据ID获取资源
    pub async fn get_resource_by_id(&self, id: i64) -> Result<Option<SysResource>> {
        self.resource_repo.find_by_id(id).await
    }
    
    /// 根据编码获取资源
    pub async fn get_resource_by_code(&self, code: &str) -> Result<Option<SysResource>> {
        self.resource_repo.find_by_code(code).await
    }
    
    /// 根据父级ID获取子资源列表
    pub async fn get_resources_by_parent_id(&self, parent_id: Option<i64>) -> Result<Vec<SysResource>> {
        self.resource_repo.find_by_parent_id(parent_id).await
    }
    
    /// 根据资源类型获取资源列表
    pub async fn get_resources_by_type(&self, resource_type: i32) -> Result<Vec<SysResource>> {
        self.resource_repo.find_by_resource_type(resource_type).await
    }
    
    /// 分页查询资源
    pub async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysResource>> {
        self.resource_repo.find_page(pagination).await
    }
    
    /// 查询所有资源（不分页）
    pub async fn find_all(&self) -> Result<Vec<SysResource>> {
        self.resource_repo.find_all().await
    }
    
    /// 软删除资源
    pub async fn delete_resource(&self, id: i64) -> Result<()> {
        self.resource_repo.soft_delete(id).await
    }
    
    /// 物理删除资源
    pub async fn physical_delete_resource(&self, id: i64) -> Result<()> {
        self.resource_repo.physical_delete(id).await
    }
    
    /// 批量删除资源
    /// 
    /// # Arguments
    /// * `ids` - 要删除的资源ID列表
    /// * `physical` - 是否物理删除（true=物理删除，false=软删除）
    pub async fn batch_delete_resources(&self, ids: Vec<i64>, physical: bool) -> Result<usize> {
        if physical {
            self.resource_repo.batch_physical_delete(ids).await
        } else {
            self.resource_repo.batch_soft_delete(ids).await
        }
    }
}

impl IBaseService for SysResourceService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
