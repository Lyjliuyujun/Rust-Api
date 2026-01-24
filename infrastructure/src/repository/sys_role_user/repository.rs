//! 角色用户关联 Repository 实现（基于 Diesel）

use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use shared::Result;
use crate::models::SysRoleUser;
use super::SysRoleUserRepository;

use crate::database::DatabasePool;
use crate::schema::{self, sys_role_user};
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn};

/// 基于 Diesel 的角色用户关联Repository实现
pub struct DieselSysRoleUserRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysRoleUserRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysRoleUserRepository for DieselSysRoleUserRepository {
    async fn find_role_ids_by_user_id(&self, user_id_value: i64) -> Result<Vec<i64>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role_user::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_role_user
                .filter(is_deleted.eq(false))
                .filter(user_id.eq(user_id_value))
                .select(role_id)
                .load::<i64>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn save(&self, role_user: SysRoleUser) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role_user::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::insert_into(sys_role_user)
                .values(&role_user)
                .on_conflict(id)
                .do_update()
                .set(&role_user)
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn delete_by_user_id_and_role_id(&self, user_id_value: i64, role_id_value: i64) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role_user::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::update(sys_role_user)
                .filter(user_id.eq(user_id_value))
                .filter(role_id.eq(role_id_value))
                .set(is_deleted.eq(true))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
