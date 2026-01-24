//! API权限服务实现

use std::sync::Arc;
use std::collections::HashSet;
use async_trait::async_trait;
use shared::{Result, CacheService as CacheServiceTrait};
use infrastructure::{
    SysRoleUserRepository, SysRoleResourceRepository, SysResourceApiRelationRepository,
    SysApiRepository, IApiPermissionService, CacheService,
};
use super::super::base_service::BaseService;

/// API权限服务实现
/// 
/// 实现 `IApiPermissionService` trait，提供API权限验证功能
pub struct ApiPermissionService {
    role_user_repo: Arc<dyn SysRoleUserRepository>,
    role_resource_repo: Arc<dyn SysRoleResourceRepository>,
    resource_api_relation_repo: Arc<dyn SysResourceApiRelationRepository>,
    api_repo: Arc<dyn SysApiRepository>,
    base_service: BaseService,
}

impl ApiPermissionService {
    pub fn new(
        role_user_repo: Arc<dyn SysRoleUserRepository>,
        role_resource_repo: Arc<dyn SysRoleResourceRepository>,
        resource_api_relation_repo: Arc<dyn SysResourceApiRelationRepository>,
        api_repo: Arc<dyn SysApiRepository>,
    ) -> Self {
        Self {
            role_user_repo,
            role_resource_repo,
            resource_api_relation_repo,
            api_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<CacheService> {
        self.base_service.get_cache()
    }
    
    /// 获取缓存键
    fn get_cache_key(&self, user_id: i64) -> String {
        format!("user_api_codes:{}", user_id)
    }
}

#[async_trait::async_trait]
impl IApiPermissionService for ApiPermissionService {
    async fn validate(&self, user_id: i64, api_codes: &[String]) -> Result<bool> {
        if api_codes.is_empty() {
            return Ok(false);
        }
        
        // 1. 从缓存获取用户API权限编码集合
        let cache_key = self.get_cache_key(user_id);
        if let Some(cached_codes) = self.cache().get::<HashSet<String>>(&cache_key).await? {
            if !cached_codes.is_empty() {
                // 检查是否有任一API编码在缓存中（不区分大小写）
                return Ok(api_codes.iter().any(|code| {
                    cached_codes.iter().any(|cached| {
                        cached.eq_ignore_ascii_case(code)
                    })
                }));
            }
        }
        
        // 2. 查询用户角色
        let role_ids = self.role_user_repo.find_role_ids_by_user_id(user_id).await?;
        if role_ids.is_empty() {
            // 缓存空结果（5分钟）
            let empty_set: HashSet<String> = HashSet::new();
            self.cache().set(&cache_key, &empty_set, std::time::Duration::from_secs(300)).await?;
            return Ok(false);
        }
        
        // 3. 查询角色关联的资源
        let resource_ids = self.role_resource_repo.find_resource_ids_by_role_ids(role_ids).await?;
        if resource_ids.is_empty() {
            // 缓存空结果（5分钟）
            let empty_set: HashSet<String> = HashSet::new();
            self.cache().set(&cache_key, &empty_set, std::time::Duration::from_secs(300)).await?;
            return Ok(false);
        }
        
        // 4. 查询资源关联的API
        let api_ids = self.resource_api_relation_repo.find_api_ids_by_resource_ids(resource_ids).await?;
        if api_ids.is_empty() {
            // 缓存空结果（5分钟）
            let empty_set: HashSet<String> = HashSet::new();
            self.cache().set(&cache_key, &empty_set, std::time::Duration::from_secs(300)).await?;
            return Ok(false);
        }
        
        // 5. 查询API编码列表
        let user_api_codes = self.api_repo.find_codes_by_ids(api_ids).await?;
        let user_api_codes_set: HashSet<String> = user_api_codes.into_iter().collect();
        
        // 6. 缓存结果（缓存5分钟）
        self.cache().set(&cache_key, &user_api_codes_set, std::time::Duration::from_secs(300)).await?;
        
        // 7. 验证权限（不区分大小写）
        Ok(api_codes.iter().any(|code| {
            user_api_codes_set.iter().any(|cached| {
                cached.eq_ignore_ascii_case(code)
            })
        }))
    }
}
