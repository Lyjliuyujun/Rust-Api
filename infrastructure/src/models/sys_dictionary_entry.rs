//! 数据字典明细实体

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_dictionary_entry;

/// 数据字典明细
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset, Identifiable)]
#[diesel(table_name = sys_dictionary_entry)]
pub struct SysDictionaryEntry {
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
    /// 数据字典ID
    pub dictionary_header_id: i64,
    /// 上级ID（树形结构）
    pub parent_id: Option<i64>,
    /// 名称
    pub title: String,
    /// 数据值
    pub code: String,
    /// 描述
    pub description: Option<String>,
    /// 排序
    pub order_index: Option<i32>,
    /// 扩展字段1
    pub ex1: Option<String>,
    /// 扩展字段2
    pub ex2: Option<String>,
    /// 扩展字段3
    pub ex3: Option<String>,
    /// 扩展字段4
    pub ex4: Option<String>,
    /// 扩展字段5
    pub ex5: Option<String>,
}

impl SysDictionaryEntry {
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
