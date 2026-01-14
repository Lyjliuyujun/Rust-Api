use sqlx::{PgPool, postgres::PgPoolOptions};
use std::sync::Arc;
use crate::config::DatabaseConfig;
use anyhow::Result;

/// 数据库连接池（支持读写分离）
pub struct DatabasePool {
    master: PgPool,
    slaves: Vec<PgPool>,
}

impl DatabasePool {
    /// 创建数据库连接池
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let master = PgPoolOptions::new()
            .max_connections(config.max_connections)
            .connect(&config.master_url)
            .await?;
        
        let mut slaves = Vec::new();
        for slave_url in &config.slave_urls {
            let slave = PgPoolOptions::new()
                .max_connections(config.max_connections / 2)
                .connect(slave_url)
                .await?;
            slaves.push(slave);
        }
        
        Ok(Self { master, slaves })
    }
    
    /// 获取读连接池（从库）
    pub fn get_read_pool(&self) -> &PgPool {
        if self.slaves.is_empty() {
            &self.master
        } else {
            // 简单的轮询负载均衡
            use std::sync::atomic::{AtomicUsize, Ordering};
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let idx = COUNTER.fetch_add(1, Ordering::Relaxed) % self.slaves.len();
            &self.slaves[idx]
        }
    }
    
    /// 获取写连接池（主库）
    pub fn get_write_pool(&self) -> &PgPool {
        &self.master
    }
    
    /// 获取主库连接池（兼容性方法）
    pub fn pool(&self) -> &PgPool {
        &self.master
    }
}

/// 全局数据库连接池
static DB_POOL: tokio::sync::OnceCell<Arc<DatabasePool>> = tokio::sync::OnceCell::const_new();

/// 初始化数据库连接池
pub async fn init_database_pool(config: &DatabaseConfig) -> Result<()> {
    let pool = DatabasePool::new(config).await?;
    DB_POOL.set(Arc::new(pool)).map_err(|_| anyhow::anyhow!("数据库连接池已初始化"))?;
    Ok(())
}

/// 获取数据库连接池
pub fn get_database_pool() -> Arc<DatabasePool> {
    DB_POOL.get().expect("数据库连接池未初始化").clone()
}
