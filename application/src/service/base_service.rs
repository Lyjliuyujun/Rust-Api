//! 基础服务接口和实现
//! 
//! 提供通用服务能力的模板实现，包括缓存服务访问等。
//! 
//! 所有业务服务都应实现 `IBaseService` trait 或组合 `BaseService`，
//! 以提供统一的通用能力（如缓存、日志等）。

use std::sync::Arc;
use async_trait::async_trait;
use infrastructure::{CacheService, get_cache_service};

/// 基础服务接口
/// 
/// 定义通用服务能力，所有服务都应实现此接口
/// 
/// **注意**：虽然使用了 `#[async_trait]`，但当前 `cache()` 方法是同步的。
/// 保留 `async_trait` 是为了未来可能的异步扩展。
pub trait IBaseService: Send + Sync {
    /// 获取缓存服务
    /// 
    /// 返回可选的缓存服务实例，如果服务不需要缓存，可以返回 `None`
    fn cache(&self) -> Option<Arc<CacheService>>;
}

/// 基础服务实现
/// 
/// 提供通用服务能力：
/// - 缓存服务（通过 `get_cache_service()` 获取全局缓存服务）
/// - 日志服务（通过 tracing）
/// - 对象映射（通过 serde）
pub struct BaseService;

impl BaseService {
    /// 创建基础服务实例
    pub fn new() -> Self {
        Self
    }
    
    /// 获取缓存服务
    /// 
    /// 返回全局缓存服务实例
    pub fn get_cache(&self) -> Arc<CacheService> {
        get_cache_service()
    }
}

impl IBaseService for BaseService {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(self.get_cache())
    }
}

impl Default for BaseService {
    fn default() -> Self {
        Self::new()
    }
}
