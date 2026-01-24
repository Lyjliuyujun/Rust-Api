//! 资源API关联业务模型（直接使用 Diesel 模型）

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_resource_api_relation;

/// 资源API关联业务模型
/// 
/// 直接使用 Diesel 模型，包含完整的审计字段、软删除、乐观锁等
/// 表名：sys_resource_api_relation
/// 多对多关联表（SysResource ↔ SysApi）
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset, Identifiable)]
#[diesel(table_name = sys_resource_api_relation)]
pub struct SysResourceApiRelation {
    // BaseEntity 字段
    pub id: i64,
    pub created_user_id: Option<i64>,
    pub created_user_name: Option<String>,
    pub created_time: Option<chrono::DateTime<chrono::Utc>>,
    pub version: i64,
    pub is_deleted: bool,
    pub owner_id: Option<i64>,
    pub owner_org_id: Option<i64>,
    pub updated_user_id: Option<i64>,
    pub updated_user_name: Option<String>,
    pub updated_time: Option<chrono::DateTime<chrono::Utc>>,
    
    // 业务字段
    pub resource_id: i64,  // 资源ID
    pub api_id: i64,  // API ID
}

impl SysResourceApiRelation {
    /// 更新版本号和更新时间
    pub fn touch(&mut self) {
        self.version += 1;
        self.updated_time = Some(chrono::Utc::now());
    }
    
    /// 软删除
    pub fn soft_delete(&mut self) {
        self.is_deleted = true;
        self.touch();
    }
    
    /// 设置创建信息
    pub fn set_created_info(&mut self, user_id: Option<i64>, user_name: Option<String>) {
        self.created_user_id = user_id;
        self.created_user_name = user_name;
        self.created_time = Some(chrono::Utc::now());
    }
    
    /// 设置更新信息
    pub fn set_updated_info(&mut self, user_id: Option<i64>, user_name: Option<String>) {
        self.updated_user_id = user_id;
        self.updated_user_name = user_name;
        self.touch();
    }
}
