//! 系统资源 Repository 实现（基于 Diesel）

use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysResource;
use super::SysResourceRepository;

use crate::database::DatabasePool;
use crate::schema::{self, sys_resource};
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn, PgConn};

/// 基于 Diesel 的系统资源Repository实现
pub struct DieselSysResourceRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysResourceRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysResourceRepository for DieselSysResourceRepository {
    async fn save(&self, mut resource: SysResource) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            
            // 更新版本号和更新时间
            resource.touch();

            diesel::insert_into(sys_resource)
                .values(&resource)
                .on_conflict(id)
                .do_update()
                .set(&resource)
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_id(&self, resource_id: i64) -> Result<Option<SysResource>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let result = sys_resource
                .filter(is_deleted.eq(false))
                .find(resource_id)
                .first::<SysResource>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_code(&self, code_str: &str) -> Result<Option<SysResource>> {
        let pool = self.pool.clone();
        let code_value = code_str.to_string();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let result = sys_resource
                .filter(is_deleted.eq(false))
                .filter(code.eq(code_value))
                .first::<SysResource>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_parent_id(&self, parent_id_param: Option<i64>) -> Result<Vec<SysResource>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let mut query = sys_resource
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
                .load::<SysResource>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_resource_type(&self, resource_type_value: i32) -> Result<Vec<SysResource>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_resource
                .filter(is_deleted.eq(false))
                .filter(resource_type.eq(resource_type_value))
                .order(order_index.asc().nulls_last())
                .order(id.asc())
                .load::<SysResource>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysResource>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource::dsl::*;
            use diesel::dsl::count;

            let mut conn = get_read_conn(&pool)?;
            
            // 计算总数
            let total: i64 = sys_resource
                .filter(is_deleted.eq(false))
                .select(count(id))
                .first(&mut conn)
                .map_err(map_db_error)?;
            
            // 分页查询
            let offset = ((pagination.page - 1) * pagination.page_size) as i64;
            let limit = pagination.page_size as i64;
            
            let results = sys_resource
                .filter(is_deleted.eq(false))
                .order(order_index.asc().nulls_last())
                .order(id.desc())
                .limit(limit)
                .offset(offset)
                .load::<SysResource>(&mut conn)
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
    
    async fn find_all(&self) -> Result<Vec<SysResource>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_resource
                .filter(is_deleted.eq(false))
                .order(order_index.asc().nulls_last())
                .order(id.desc())
                .load::<SysResource>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn soft_delete(&self, id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::update(sys_resource.find(id))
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
            use schema::sys_resource::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::delete(sys_resource.find(id))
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
            use schema::sys_resource::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::update(sys_resource.filter(id.eq_any(ids)))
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
            use schema::sys_resource::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::delete(sys_resource.filter(id.eq_any(ids)))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(count)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
