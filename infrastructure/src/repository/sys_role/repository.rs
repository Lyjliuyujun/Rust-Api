//! 系统角色 Repository 实现（基于 Diesel）

use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysRole;
use crate::repository::sys_role::SysRoleRepository;

use crate::database::DatabasePool;
use crate::schema::{self, sys_role};
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn, PgConn};

/// 基于 Diesel 的系统角色Repository实现
pub struct DieselSysRoleRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysRoleRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysRoleRepository for DieselSysRoleRepository {
    async fn save(&self, mut role: SysRole) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            
            // 更新版本号和更新时间
            role.touch();

            diesel::insert_into(sys_role)
                .values(&role)
                .on_conflict(id)
                .do_update()
                .set(&role)
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<SysRole>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            let result = sys_role
                .filter(is_deleted.eq(false))
                .find(id)
                .first::<SysRole>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_code(&self, code: &str) -> Result<Option<SysRole>> {
        let pool = self.pool.clone();
        let code_value = code.to_string();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            let result = sys_role
                .filter(is_deleted.eq(false))
                .filter(code.eq(code_value))
                .first::<SysRole>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysRole>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;
            use diesel::dsl::count;

            let mut conn = get_write_conn(&pool)?;
            
            // 计算总数
            let total: i64 = sys_role
                .filter(is_deleted.eq(false))
                .select(count(id))
                .first(&mut conn)
                .map_err(map_db_error)?;
            
            // 分页查询
            let offset = ((pagination.page - 1) * pagination.page_size) as i64;
            let limit = pagination.page_size as i64;
            
            let results = sys_role
                .filter(is_deleted.eq(false))
                .order(id.desc())
                .limit(limit)
                .offset(offset)
                .load::<SysRole>(&mut conn)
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
    
    async fn find_all(&self) -> Result<Vec<SysRole>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_role
                .filter(is_deleted.eq(false))
                .order(id.desc())
                .load::<SysRole>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn soft_delete(&self, id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::update(sys_role.find(id))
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
            use schema::sys_role::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::delete(sys_role.find(id))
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
            use schema::sys_role::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::update(sys_role.filter(id.eq_any(ids)))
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
            use schema::sys_role::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::delete(sys_role.filter(id.eq_any(ids)))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(count)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
