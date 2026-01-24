//! 系统用户 Repository 实现（基于 Diesel）

use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, PooledConnection};
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysUser;
use super::SysUserRepository;

use crate::database::DatabasePool;
use crate::schema::{self, sys_user};
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn, PgConn};

/// 基于 Diesel 的系统用户Repository实现
pub struct DieselSysUserRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysUserRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysUserRepository for DieselSysUserRepository {
    async fn save(&self, mut user: SysUser) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_user::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            
            // 更新版本号和更新时间
            user.touch();

            diesel::insert_into(sys_user)
                .values(&user)
                .on_conflict(id)
                .do_update()
                .set(&user)
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_id(&self, user_id: i64) -> Result<Option<SysUser>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_user::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            let result = sys_user
                .filter(is_deleted.eq(false))
                .find(user_id)
                .first::<SysUser>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_username(&self, username_str: &str) -> Result<Option<SysUser>> {
        let pool = self.pool.clone();
        let username_value = username_str.to_string();
        tokio::task::spawn_blocking(move || {
            use schema::sys_user::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            let result = sys_user
                .filter(is_deleted.eq(false))
                .filter(username.eq(username_value))
                .first::<SysUser>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysUser>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_user::dsl::*;
            use diesel::dsl::count;

            let mut conn = get_write_conn(&pool)?;
            
            // 计算总数
            let total: i64 = sys_user
                .filter(is_deleted.eq(false))
                .select(count(id))
                .first(&mut conn)
                .map_err(map_db_error)?;
            
            // 分页查询
            let offset = ((pagination.page - 1) * pagination.page_size) as i64;
            let limit = pagination.page_size as i64;
            
            let results = sys_user
                .filter(is_deleted.eq(false))
                .order(id.desc())
                .limit(limit)
                .offset(offset)
                .load::<SysUser>(&mut conn)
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
    
    async fn find_all(&self) -> Result<Vec<SysUser>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_user::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_user
                .filter(is_deleted.eq(false))
                .order(id.desc())
                .load::<SysUser>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn soft_delete(&self, user_id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_user::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::update(sys_user.find(user_id))
                .set(is_deleted.eq(true))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn physical_delete(&self, user_id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_user::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::delete(sys_user.find(user_id))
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
            use schema::sys_user::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::update(sys_user.filter(id.eq_any(ids)))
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
            use schema::sys_user::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::delete(sys_user.filter(id.eq_any(ids)))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(count)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
