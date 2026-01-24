//! 角色资源关联 Repository 实现（基于 Diesel）

use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use shared::Result;
use super::SysRoleResourceRepository;

use crate::database::DatabasePool;
use crate::schema::{self, sys_role_resource};
use crate::repository::base_repository::{map_db_error, get_read_conn};

/// 基于 Diesel 的角色资源关联Repository实现
pub struct DieselSysRoleResourceRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysRoleResourceRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysRoleResourceRepository for DieselSysRoleResourceRepository {
    async fn find_resource_ids_by_role_ids(&self, role_ids: Vec<i64>) -> Result<Vec<i64>> {
        if role_ids.is_empty() {
            return Ok(vec![]);
        }

        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_role_resource::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_role_resource
                .filter(is_deleted.eq(false))
                .filter(role_id.eq_any(role_ids))
                .select(resource_id)
                .load::<i64>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
