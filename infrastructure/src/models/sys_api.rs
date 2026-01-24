//! 系统API业务模型（直接使用 Diesel 模型）

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_api;

/// API匹配模式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ApiMatchMode {
    #[default]
    #[serde(rename = "0")]
    Exact = 0,  // 精确匹配
    #[serde(rename = "1")]
    Path = 1,  // 路径匹配
    #[serde(rename = "2")]
    Prefix = 2,  // 前缀匹配
}

/// 系统API业务模型
/// 
/// 直接使用 Diesel 模型，包含完整的审计字段、软删除、乐观锁等
/// 表名：sys_api
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset, Identifiable)]
#[diesel(table_name = sys_api)]
pub struct SysApi {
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
    pub code: String,  // API编码（唯一标识，最大长度100）
    pub name: String,  // API名称（最大长度200）
    pub description: Option<String>,  // API描述（最大长度500）
    pub path: String,  // API路径（最大长度500）
    pub method: String,  // HTTP方法（GET/POST/PUT/DELETE/ALL，最大长度10，默认"GET"）
    pub match_mode: i32,  // 匹配模式（0-精确匹配，1-路径匹配，2-前缀匹配，默认0）
    pub status: i32,  // 状态（1-启用，0-禁用，默认1）
    pub is_public: bool,  // 是否公开接口（公开接口无需权限验证，默认false）
    pub order_index: i32,  // 排序（默认0）
}

impl SysApi {
    /// 获取匹配模式枚举
    pub fn match_mode_enum(&self) -> ApiMatchMode {
        match self.match_mode {
            0 => ApiMatchMode::Exact,
            1 => ApiMatchMode::Path,
            2 => ApiMatchMode::Prefix,
            _ => ApiMatchMode::Exact,
        }
    }
    
    /// 设置匹配模式枚举
    pub fn set_match_mode_enum(&mut self, match_mode: ApiMatchMode) {
        self.match_mode = match_mode as i32;
    }
    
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
