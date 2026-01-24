use std::sync::Arc;

use anyhow::Result;
use diesel::pg::PgConnection;
use diesel::r2d2::{self, ConnectionManager};

use crate::config::DatabaseConfig;

/// Diesel 数据库连接池类型
pub type PgPool = r2d2::Pool<ConnectionManager<PgConnection>>;

/// 数据库连接池（支持读写分离，基于 Diesel + r2d2）
pub struct DatabasePool {
    master: PgPool,
    slaves: Vec<PgPool>,
}

impl DatabasePool {
    /// 创建数据库连接池
    ///
    /// 注意：Diesel 是同步 API，这里仅初始化连接池，不进行任何异步操作，
    /// 仍然保留 `async fn` 签名以兼容现有调用方。
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let master = create_pool(&config.master_url, config.max_connections)?;

        let mut slaves = Vec::new();
        for slave_url in &config.slave_urls {
            // 从库可以使用较少的连接数
            let max_conn = (config.max_connections / 2).max(1);
            let slave = create_pool(slave_url, max_conn)?;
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

fn create_pool(database_url: &str, max_connections: u32) -> Result<PgPool> {
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = r2d2::Pool::builder()
        .max_size(max_connections)
        .build(manager)?;
    Ok(pool)
}

/// 全局数据库连接池
static DB_POOL: tokio::sync::OnceCell<Arc<DatabasePool>> = tokio::sync::OnceCell::const_new();

/// 初始化数据库连接池
pub async fn init_database_pool(config: &DatabaseConfig) -> Result<()> {
    let pool = DatabasePool::new(config).await?;
    DB_POOL
        .set(Arc::new(pool))
        .map_err(|_| anyhow::anyhow!("数据库连接池已初始化"))?;
    Ok(())
}

/// 获取数据库连接池
pub fn get_database_pool() -> Arc<DatabasePool> {
    DB_POOL
        .get()
        .expect("数据库连接池未初始化")
        .clone()
}
