//! 审计日志实体
//! 
//! 注意：继承 BaseEntityCreate + IBaseTenant（租户接口）

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_audit;

/// 审计日志
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, Identifiable)]
#[diesel(table_name = sys_audit)]
pub struct SysAudit {
    // BaseEntityCreate 字段（仅创建相关字段，不可更新）
    pub id: i64,
    pub created_user_id: Option<i64>,
    pub created_user_name: Option<String>,
    pub created_time: Option<chrono::DateTime<chrono::Utc>>,
    
    // 租户属性（IBaseTenant）
    /// 租户ID（不可更新）
    pub tenant_id: Option<i64>,
    
    // 业务字段
    /// 事件唯一标识
    pub event_id: Option<i64>,
    /// 事件类型（例如：登录、登出、数据修改等）
    pub event_type: Option<String>,
    /// 实体类型
    pub entity_type: Option<String>,
    /// 属性名
    pub property_name: Option<String>,
    /// 主键
    pub primary_key: i64,
    /// 改前值
    pub before_value: Option<String>,
    /// 改后值
    pub after_value: Option<String>,
    /// 描述
    pub description: Option<String>,
}
