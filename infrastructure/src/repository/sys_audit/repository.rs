use std::sync::Arc;
use diesel::prelude::*;
use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysAudit;
use crate::schema::sys_audit;
use crate::schema::sys_audit::dsl::*;
use crate::repository::base_repository::{get_write_conn, get_read_conn, map_db_error};
use crate::database::DatabasePool;
use super::SysAuditRepository;

/// Diesel 实现的 SysAuditRepository
pub struct DieselSysAuditRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysAuditRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysAuditRepository for DieselSysAuditRepository {
    async fn save(&self, audit: SysAudit) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_write_conn(&pool)?;
            diesel::insert_into(sys_audit)
                .values(&audit)
                .execute(&mut conn)
                .map_err(map_db_error)?;
            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_id(&self, id_value: i64) -> Result<Option<SysAudit>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_read_conn(&pool)?;
            sys_audit
                .filter(id.eq(id_value))
                .first::<SysAudit>(&mut conn)
                .optional()
                .map_err(map_db_error)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_entity_type(&self, entity_type_value: &str, tenant_id_value: Option<i64>) -> Result<Vec<SysAudit>> {
        let pool = self.pool.clone();
        let entity_type_str = entity_type_value.to_string();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_read_conn(&pool)?;
            let mut query = sys_audit
                .filter(entity_type.eq(entity_type_str))
                .into_boxed();
            
            if let Some(tid) = tenant_id_value {
                query = query.filter(tenant_id.eq(tid));
            }
            
            query
                .order(created_time.desc().nulls_last())
                .load::<SysAudit>(&mut conn)
                .map_err(map_db_error)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysAudit>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_read_conn(&pool)?;
            
            let total: i64 = sys_audit
                .count()
                .get_result(&mut conn)
                .map_err(map_db_error)?;
            
            let items = sys_audit
                .order(created_time.desc().nulls_last())
                .limit(pagination.page_size as i64)
                .offset(((pagination.page - 1) * pagination.page_size) as i64)
                .load::<SysAudit>(&mut conn)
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
