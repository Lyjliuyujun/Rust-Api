use crate::Result;
use std::time::Duration;
use async_trait::async_trait;

/// 缓存服务 trait
#[async_trait]
pub trait CacheService: Send + Sync {
    /// 获取缓存值
    async fn get<T>(&self, key: &str) -> Result<Option<T>>
    where
        T: for<'de> serde::Deserialize<'de> + Send + Sync;
    
    /// 设置缓存值
    async fn set<T>(&self, key: &str, value: &T, ttl: Duration) -> Result<()>
    where
        T: serde::Serialize + Send + Sync;
    
    /// 删除缓存
    async fn delete(&self, key: &str) -> Result<()>;
}
