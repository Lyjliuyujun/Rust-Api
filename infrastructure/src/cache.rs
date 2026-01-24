use moka::future::Cache;
use redis::{Client as RedisClient, AsyncCommands};
use std::sync::Arc;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use async_trait::async_trait;
use shared::{Result, CacheService as CacheServiceTrait};
use crate::config::RedisConfig;

/// 多级缓存服务（本地缓存 + Redis）
pub struct CacheService {
    local: Cache<String, Vec<u8>>,
    remote: Arc<RedisClient>,
}

impl CacheService {
    /// 创建缓存服务
    pub async fn new(config: &RedisConfig) -> Result<Self> {
        let client = RedisClient::open(config.url.as_str())
            .map_err(|e| shared::AppError::Redis(e))?;
        
        // 本地缓存配置：最大1000个条目，TTL 5分钟
        let local = Cache::builder()
            .max_capacity(1000)
            .time_to_live(Duration::from_secs(300))
            .build();
        
        Ok(Self {
            local,
            remote: Arc::new(client),
        })
    }
}

#[async_trait::async_trait]
impl CacheServiceTrait for CacheService {
    async fn get<T>(&self, key: &str) -> Result<Option<T>>
    where
        T: for<'de> serde::Deserialize<'de> + Send + Sync,
    {
        // L1: 本地缓存
        if let Some(value) = self.local.get(key).await {
            return Ok(Some(serde_json::from_slice(&value)
                .map_err(|e| shared::AppError::Serialization(e))?));
        }
        
        // L2: Redis缓存
        let mut conn = self.remote.get_multiplexed_async_connection().await
            .map_err(|e| shared::AppError::Redis(e))?;
        let redis_result: std::result::Result<Option<Vec<u8>>, redis::RedisError> = conn.get(key).await;
        match redis_result {
            Ok(Some(value)) => {
                // 写入本地缓存
                let value_clone = value.clone();
                self.local.insert(key.to_string(), value_clone).await;
                // 反序列化
                let result: T = serde_json::from_slice::<T>(&value)
                    .map_err(|e| shared::AppError::Serialization(e))?;
                return Ok(Some(result));
            }
            Ok(None) => {
                // Key不存在，返回None
            }
            Err(e) => {
                return Err(shared::AppError::Redis(e));
            }
        }
        
        Ok(None)
    }
    
    async fn set<T>(&self, key: &str, value: &T, ttl: Duration) -> Result<()>
    where
        T: serde::Serialize + Send + Sync,
    {
        let serialized = serde_json::to_vec(value)
            .map_err(|e| shared::AppError::Serialization(e))?;
        
        // 写入本地缓存
        self.local.insert(key.to_string(), serialized.clone()).await;
        
        // 写入Redis
        let mut conn = self.remote.get_multiplexed_async_connection().await
            .map_err(|e| shared::AppError::Redis(e))?;
        conn.set_ex::<_, _, ()>(key, serialized, ttl.as_secs()).await
            .map_err(|e| shared::AppError::Redis(e))?;
        
        Ok(())
    }
    
    async fn delete(&self, key: &str) -> Result<()> {
        self.local.invalidate(key).await;
        
        let mut conn = self.remote.get_multiplexed_async_connection().await
            .map_err(|e| shared::AppError::Redis(e))?;
        conn.del::<_, ()>(key).await
            .map_err(|e| shared::AppError::Redis(e))?;
        
        Ok(())
    }
}

/// 全局缓存服务
static CACHE_SERVICE: tokio::sync::OnceCell<Arc<CacheService>> = tokio::sync::OnceCell::const_new();

/// 初始化缓存服务
pub async fn init_cache_service(config: &RedisConfig) -> Result<()> {
    let service = CacheService::new(config).await?;
    CACHE_SERVICE.set(Arc::new(service))
        .map_err(|_| shared::AppError::Internal(anyhow::anyhow!("缓存服务已初始化")))?;
    Ok(())
}

/// 获取缓存服务
pub fn get_cache_service() -> Arc<CacheService> {
    CACHE_SERVICE.get().expect("缓存服务未初始化").clone()
}
