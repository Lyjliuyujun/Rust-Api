//! 系统组织 Repository 实现（基于 Diesel）

use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysOrg;
use super::SysOrgRepository;

use crate::database::DatabasePool;
use crate::schema::{self, sys_org};
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn, PgConn};

/// 基于 Diesel 的系统组织Repository实现
pub struct DieselSysOrgRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysOrgRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysOrgRepository for DieselSysOrgRepository {
    async fn save(&self, mut org: SysOrg) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_org::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            
            // 更新版本号和更新时间
            org.touch();

            diesel::insert_into(sys_org)
                .values(&org)
                .on_conflict(id)
                .do_update()
                .set(&org)
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_id(&self, org_id: i64) -> Result<Option<SysOrg>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_org::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let result = sys_org
                .filter(is_deleted.eq(false))
                .find(org_id)
                .first::<SysOrg>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_code(&self, code_str: &str) -> Result<Option<SysOrg>> {
        let pool = self.pool.clone();
        let code_value = code_str.to_string();
        tokio::task::spawn_blocking(move || {
            use schema::sys_org::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let result = sys_org
                .filter(is_deleted.eq(false))
                .filter(code.eq(code_value))
                .first::<SysOrg>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_parent_id(&self, parent_id_param: Option<i64>) -> Result<Vec<SysOrg>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_org::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let mut query = sys_org
                .filter(is_deleted.eq(false))
                .into_boxed();
            
            if let Some(pid_value) = parent_id_param {
                query = query.filter(parent_id.eq(pid_value));
            } else {
                query = query.filter(parent_id.is_null());
            }
            
            let results = query
                .order(order_index.asc().nulls_last())
                .order(id.asc())
                .load::<SysOrg>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysOrg>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_org::dsl::*;
            use diesel::dsl::count;

            let mut conn = get_read_conn(&pool)?;
            
            // 计算总数
            let total: i64 = sys_org
                .filter(is_deleted.eq(false))
                .select(count(id))
                .first(&mut conn)
                .map_err(map_db_error)?;
            
            // 分页查询
            let offset = ((pagination.page - 1) * pagination.page_size) as i64;
            let limit = pagination.page_size as i64;
            
            let results = sys_org
                .filter(is_deleted.eq(false))
                .order(order_index.asc().nulls_last())
                .order(id.desc())
                .limit(limit)
                .offset(offset)
                .load::<SysOrg>(&mut conn)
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
    
    async fn find_all(&self) -> Result<Vec<SysOrg>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_org::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_org
                .filter(is_deleted.eq(false))
                .order(order_index.asc().nulls_last())
                .order(id.desc())
                .load::<SysOrg>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn soft_delete(&self, org_id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_org::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::update(sys_org.find(org_id))
                .set(is_deleted.eq(true))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn physical_delete(&self, org_id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_org::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::delete(sys_org.find(org_id))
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
            use schema::sys_org::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::update(sys_org.filter(id.eq_any(ids)))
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
            use schema::sys_org::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::delete(sys_org.filter(id.eq_any(ids)))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(count)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
