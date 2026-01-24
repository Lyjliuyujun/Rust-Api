use std::sync::Arc;
use diesel::prelude::*;
use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysLoginLog;
use crate::schema::sys_login_log;
use crate::schema::sys_login_log::dsl::*;
use crate::repository::base_repository::{get_write_conn, get_read_conn, map_db_error};
use crate::database::DatabasePool;
use super::SysLoginLogRepository;

/// Diesel 实现的 SysLoginLogRepository
pub struct DieselSysLoginLogRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysLoginLogRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysLoginLogRepository for DieselSysLoginLogRepository {
    async fn save(&self, log: SysLoginLog) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_write_conn(&pool)?;
            diesel::insert_into(sys_login_log)
                .values(&log)
                .execute(&mut conn)
                .map_err(map_db_error)?;
            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_id(&self, id_value: i64) -> Result<Option<SysLoginLog>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_read_conn(&pool)?;
            sys_login_log
                .filter(id.eq(id_value))
                .first::<SysLoginLog>(&mut conn)
                .optional()
                .map_err(map_db_error)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysLoginLog>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_read_conn(&pool)?;
            
            let total: i64 = sys_login_log
                .count()
                .get_result(&mut conn)
                .map_err(map_db_error)?;
            
            let items = sys_login_log
                .order(created_time.desc().nulls_last())
                .limit(pagination.page_size as i64)
                .offset(((pagination.page - 1) * pagination.page_size) as i64)
                .load::<SysLoginLog>(&mut conn)
                .map_err(map_db_error)?;
            
            Ok(PaginatedResponse {
                items,
                total: total as u64,
                page: pagination.page,
                page_size: pagination.page_size,
            })
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
