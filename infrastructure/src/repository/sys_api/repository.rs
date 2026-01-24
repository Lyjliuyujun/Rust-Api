//! 系统API Repository 实现（基于 Diesel）

use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysApi;
use super::SysApiRepository;

use crate::database::DatabasePool;
use crate::schema::{self, sys_api};
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn, PgConn};

/// 基于 Diesel 的系统API Repository实现
pub struct DieselSysApiRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysApiRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysApiRepository for DieselSysApiRepository {
    async fn save(&self, mut api: SysApi) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            
            // 更新版本号和更新时间
            api.touch();

            diesel::insert_into(sys_api)
                .values(&api)
                .on_conflict(id)
                .do_update()
                .set(&api)
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_id(&self, api_id: i64) -> Result<Option<SysApi>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let result = sys_api
                .filter(is_deleted.eq(false))
                .find(api_id)
                .first::<SysApi>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_code(&self, code_str: &str) -> Result<Option<SysApi>> {
        let pool = self.pool.clone();
        let code_value = code_str.to_string();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let result = sys_api
                .filter(is_deleted.eq(false))
                .filter(code.eq(code_value))
                .first::<SysApi>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_codes_by_ids(&self, api_ids: Vec<i64>) -> Result<Vec<String>> {
        if api_ids.is_empty() {
            return Ok(vec![]);
        }

        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_api
                .filter(is_deleted.eq(false))
                .filter(status.eq(1))
                .filter(id.eq_any(api_ids))
                .select(code)
                .load::<String>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_path_and_method(&self, path_str: &str, method_str: &str) -> Result<Vec<SysApi>> {
        let pool = self.pool.clone();
        let path_value = path_str.to_string();
        let method_value = method_str.to_string();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_api
                .filter(is_deleted.eq(false))
                .filter(path.eq(path_value))
                .filter(method.eq(method_value))
                .order(order_index.asc())
                .order(id.asc())
                .load::<SysApi>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysApi>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;
            use diesel::dsl::count;

            let mut conn = get_read_conn(&pool)?;
            
            // 计算总数
            let total: i64 = sys_api
                .filter(is_deleted.eq(false))
                .select(count(id))
                .first(&mut conn)
                .map_err(map_db_error)?;
            
            // 分页查询
            let offset = ((pagination.page - 1) * pagination.page_size) as i64;
            let limit = pagination.page_size as i64;
            
            let results = sys_api
                .filter(is_deleted.eq(false))
                .order(order_index.asc())
                .order(id.desc())
                .limit(limit)
                .offset(offset)
                .load::<SysApi>(&mut conn)
                .map_err(map_db_error)?;

            Ok(PaginatedResponse {
                items: results,
                total: total as u64,
                page: pagination.page,
                page_size: pagination.page_size,
            })
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn find_all(&self) -> Result<Vec<SysApi>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_api
                .filter(is_deleted.eq(false))
                .order(id.desc())
                .load::<SysApi>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn soft_delete(&self, id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::update(sys_api.find(id))
                .set(is_deleted.eq(true))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn physical_delete(&self, id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::delete(sys_api.find(id))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn batch_soft_delete(&self, ids: Vec<i64>) -> Result<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::update(sys_api.filter(id.eq_any(ids)))
                .set(is_deleted.eq(true))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(count)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn batch_physical_delete(&self, ids: Vec<i64>) -> Result<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_api::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::delete(sys_api.filter(id.eq_any(ids)))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(count)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
