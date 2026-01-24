use std::sync::Arc;
use diesel::prelude::*;
use async_trait::async_trait;
use shared::{Result, Pagination, PaginatedResponse};
use crate::models::SysAttachment;
use crate::schema::sys_attachment;
use crate::repository::base_repository::{get_write_conn, get_read_conn, map_db_error};
use crate::database::DatabasePool;
use super::SysAttachmentRepository;
use diesel::ExpressionMethods;

/// Diesel 实现的 SysAttachmentRepository
pub struct DieselSysAttachmentRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysAttachmentRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysAttachmentRepository for DieselSysAttachmentRepository {
    async fn save(&self, attachment: SysAttachment) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use crate::schema::sys_attachment::dsl::*;
            let mut conn = get_write_conn(&pool)?;
            diesel::insert_into(sys_attachment)
                .values(&attachment)
                .on_conflict(id)
                .do_update()
                .set(&attachment)
                .execute(&mut conn)
                .map_err(map_db_error)?;
            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_id(&self, id_value: i64) -> Result<Option<SysAttachment>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use crate::schema::sys_attachment::dsl::*;
            let mut conn = get_read_conn(&pool)?;
            sys_attachment
                .filter(id.eq(id_value))
                .filter(is_deleted.eq(false))
                .first::<SysAttachment>(&mut conn)
                .optional()
                .map_err(map_db_error)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_by_tag(&self, tag_value: &str) -> Result<Vec<SysAttachment>> {
        let pool = self.pool.clone();
        let tag_str = tag_value.to_string();
        tokio::task::spawn_blocking(move || {
            use crate::schema::sys_attachment::dsl::*;
            let mut conn = get_read_conn(&pool)?;
            sys_attachment
                .filter(tag.eq(tag_str))
                .filter(is_deleted.eq(false))
                .order(order_index.asc())
                .load::<SysAttachment>(&mut conn)
                .map_err(map_db_error)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }

    async fn find_page(&self, pagination: Pagination) -> Result<PaginatedResponse<SysAttachment>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use crate::schema::sys_attachment::dsl::*;
            let mut conn = get_read_conn(&pool)?;
            
            let query = sys_attachment.filter(is_deleted.eq(false));
            
            let total: i64 = query
                .count()
                .get_result(&mut conn)
                .map_err(map_db_error)?;
            
            let items = query
                .order(order_index.asc())
                .limit(pagination.page_size as i64)
                .offset(((pagination.page - 1) * pagination.page_size) as i64)
                .load::<SysAttachment>(&mut conn)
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

    async fn find_all(&self) -> Result<Vec<SysAttachment>> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            use crate::schema::sys_attachment::dsl::*;

            let mut conn = get_read_conn(&pool)?;
            let results = sys_attachment
                .filter(is_deleted.eq(false))
                .order(order_index.asc().nulls_last())
                .order(id.desc())
                .load::<SysAttachment>(&mut conn)
                .map_err(map_db_error)?;

            Ok(results)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
    
    async fn soft_delete(&self, id: i64) -> Result<()> {
        let pool = self.pool.clone();
        let entity_id = id; // 在闭包外部捕获，避免与 dsl::* 导入的 id 冲突
        tokio::task::spawn_blocking(move || {
            use crate::schema::sys_attachment::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::update(sys_attachment.find(entity_id))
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
        let entity_id = id; // 在闭包外部捕获，避免与 dsl::* 导入的 id 冲突
        tokio::task::spawn_blocking(move || {
            use crate::schema::sys_attachment::dsl::*;

            let mut conn = get_write_conn(&pool)?;
            diesel::delete(sys_attachment.find(entity_id))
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
            use crate::schema::sys_attachment::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::update(sys_attachment.filter(id.eq_any(ids)))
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
            use crate::schema::sys_attachment::dsl::*;
            use diesel::ExpressionMethods;

            let mut conn = get_write_conn(&pool)?;
            let count = diesel::delete(sys_attachment.filter(id.eq_any(ids)))
                .execute(&mut conn)
                .map_err(map_db_error)?;

            Ok(count)
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
