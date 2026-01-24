//! 系统角色 Repository 实现（基于 Diesel）

use std::sync::Arc;

use diesel::prelude::*;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysRole;
// 直接使用具体类型，不使用 trait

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

impl DieselSysRoleRepository {
    /// 保存角色（插入或更新）
    pub async fn save(&self, mut role: SysRole) -> Result<()> {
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

    /// 根据ID查找角色
    pub async fn find_by_id(&self, role_id: i64) -> Result<Option<SysRole>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            let result = sys_role
                .filter(is_deleted.eq(false))
                .find(role_id)
                .first::<SysRole>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    /// 根据编码查找角色
    pub async fn find_by_code(&self, code_str: &str) -> Result<Option<SysRole>> {
        let pool = self.pool.clone();
        let code_str = code_str.to_string();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            let result = sys_role
                .filter(is_deleted.eq(false))
                .filter(code.eq(code_str))
                .first::<SysRole>(&mut conn)
                .optional()
                .map_err(map_db_error)?;

            Ok(result)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    /// 分页查询角色
    pub async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysRole>> {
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
    
    /// 软删除角色
    pub async fn soft_delete(&self, role_id: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::update(sys_role.find(role_id))
                .set(is_deleted.eq(true))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
