//! 基础仓储工具（基于 Diesel）
//! 
//! 提供通用的数据库连接获取和错误处理工具函数，
//! 供各个实体的 Repository 复用，减少重复代码。

use std::sync::Arc;
use diesel::r2d2::PooledConnection;
use diesel::r2d2::ConnectionManager;
use shared::Result;
use crate::database::DatabasePool;

/// PostgreSQL 连接类型
pub type PgConn = PooledConnection<ConnectionManager<diesel::pg::PgConnection>>;

/// 映射数据库错误为应用错误
/// 
/// 将 Diesel 数据库操作错误转换为统一的 `AppError::Internal`
pub fn map_db_error<E: std::fmt::Display>(e: E) -> shared::AppError {
    shared::AppError::Internal(anyhow::anyhow!("数据库操作失败: {}", e))
}

/// 获取写连接（用于插入、更新、删除操作）
/// 
/// 从数据库连接池获取写连接，用于需要修改数据的操作
pub fn get_write_conn(pool: &Arc<DatabasePool>) -> Result<PgConn> {
    pool.get_write_pool()
        .get()
        .map_err(|e| map_db_error(e))
}

/// 获取读连接（用于查询操作）
/// 
/// 从数据库连接池获取读连接，用于只读查询操作
/// 如果配置了读写分离，会从从库连接池获取
pub fn get_read_conn(pool: &Arc<DatabasePool>) -> Result<PgConn> {
    pool.get_read_pool()
        .get()
        .map_err(|e| map_db_error(e))
}
