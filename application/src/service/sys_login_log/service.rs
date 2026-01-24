use std::sync::Arc;
use shared::Result;
use infrastructure::models::SysLoginLog;
use shared::snowflake::generate_snowflake_id;
use infrastructure::SysLoginLogRepository;
use super::super::base_service::{IBaseService, BaseService};

/// 创建登录日志命令
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct CreateSysLoginLogCommand {
    pub name: Option<String>,
    pub ip: Option<String>,
    pub browser: Option<String>,
    pub os: Option<String>,
    pub device: Option<String>,
    pub browser_info: Option<String>,
    pub elapsed_milliseconds: i64,
    pub status: bool,
    pub msg: Option<String>,
    pub result: Option<String>,
}

/// 登录日志服务
/// 
/// 注意：登录日志基于 BaseEntityCreate，不可更新，只能创建和查询
pub struct SysLoginLogService {
    log_repo: Arc<dyn SysLoginLogRepository>,
    base_service: BaseService,
}

impl SysLoginLogService {
    pub fn new(log_repo: Arc<dyn SysLoginLogRepository>) -> Self {
        Self {
            log_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 创建登录日志
    pub async fn create_log(&self, cmd: CreateSysLoginLogCommand) -> Result<i64> {
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        
        let log = SysLoginLog {
            id,
            created_user_id: None,
            created_user_name: None,
            created_time: Some(chrono::Utc::now()),
            name: cmd.name,
            ip: cmd.ip,
            browser: cmd.browser,
            os: cmd.os,
            device: cmd.device,
            browser_info: cmd.browser_info,
            elapsed_milliseconds: cmd.elapsed_milliseconds,
            status: cmd.status,
            msg: cmd.msg,
            result: cmd.result,
        };
        
        self.log_repo.save(log).await?;
        Ok(id)
    }
    
    /// 获取登录日志
    pub async fn get_log(&self, id: i64) -> Result<Option<SysLoginLog>> {
        self.log_repo.find_by_id(id).await
    }
}

impl IBaseService for SysLoginLogService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
