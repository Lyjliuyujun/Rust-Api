//! 资源API关联 Repository 实现（基于 Diesel）

use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use shared::Result;
use super::SysResourceApiRelationRepository;

use crate::database::DatabasePool;
use crate::schema::{self, sys_resource_api_relation};
use crate::repository::base_repository::{map_db_error, get_read_conn};

/// 基于 Diesel 的资源API关联Repository实现
pub struct DieselSysResourceApiRelationRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysResourceApiRelationRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysResourceApiRelationRepository for DieselSysResourceApiRelationRepository {
    async fn find_api_ids_by_resource_ids(&self, resource_ids: Vec<i64>) -> Result<Vec<i64>> {
        if resource_ids.is_empty() {
            return Ok(vec![]);
        }

        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use schema::sys_resource_api_relation::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_resource_api_relation
                .filter(is_deleted.eq(false))
                .filter(resource_id.eq_any(resource_ids))
                .select(api_id)
                .load::<i64>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
