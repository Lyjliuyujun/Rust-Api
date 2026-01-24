use std::sync::Arc;
use shared::Result;
use infrastructure::models::SysAudit;
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysAuditRepository;
use super::super::base_service::{IBaseService, BaseService};

/// 创建审计日志命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysAuditCommand {
    pub tenant_id: Option<i64>,
    pub event_id: Option<i64>,
    pub event_type: Option<String>,
    pub entity_type: Option<String>,
    pub property_name: Option<String>,
    pub primary_key: i64,
    pub before_value: Option<String>,
    pub after_value: Option<String>,
    pub description: Option<String>,
}

/// 审计日志服务
/// 
/// 注意：审计日志基于 BaseEntityCreate + IBaseTenant，不可更新，只能创建和查询
pub struct SysAuditService {
    audit_repo: Arc<dyn SysAuditRepository>,
    base_service: BaseService,
}

impl SysAuditService {
    pub fn new(audit_repo: Arc<dyn SysAuditRepository>) -> Self {
        Self {
            audit_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 创建审计日志
    pub async fn create_audit(&self, cmd: CreateSysAuditCommand) -> Result<i64> {
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        let audit = SysAudit {
            id,
            created_user_id: None,
            created_user_name: None,
            created_time: Some(chrono::Utc::now()),
            tenant_id: cmd.tenant_id,
            event_id: cmd.event_id,
            event_type: cmd.event_type,
            entity_type: cmd.entity_type,
            property_name: cmd.property_name,
            primary_key: cmd.primary_key,
            before_value: cmd.before_value,
            after_value: cmd.after_value,
            description: cmd.description,
        };
        
        self.audit_repo.save(audit).await?;
        Ok(id)
    }
    
    /// 获取审计日志
    pub async fn get_audit(&self, id: i64) -> Result<Option<SysAudit>> {
        self.audit_repo.find_by_id(id).await
    }
    
    /// 根据实体类型获取审计日志列表
    pub async fn get_audits_by_entity_type(&self, entity_type: &str, tenant_id: Option<i64>) -> Result<Vec<SysAudit>> {
        self.audit_repo.find_by_entity_type(entity_type, tenant_id).await
    }
}

impl IBaseService for SysAuditService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
