//! 角色数据权限范围业务模型（直接使用 Diesel 模型）

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_role_data_scope;

/// 数据权限范围类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DataScopeType {
    #[default]
    #[serde(rename = "0")]
    All = 0,  // 全部
    #[serde(rename = "1")]
    CurrentGroup = 1,  // 本Group
    #[serde(rename = "2")]
    Personal = 2,  // 个人
    #[serde(rename = "3")]
    SpecifiedGroup = 3,  // 指定Group
}

/// 角色数据权限范围业务模型
/// 
/// 直接使用 Diesel 模型，包含完整的审计字段、软删除、乐观锁等
/// 表名：sys_role_data_scope
/// 一对多关系（SysRole → SysRoleDataScope）
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset, Identifiable)]
#[diesel(table_name = sys_role_data_scope)]
pub struct SysRoleDataScope {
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
    pub role_id: i64,  // 角色ID
    pub scope_type: i32,  // 数据权限范围类型（枚举：0-全部，1-本Group，2-个人，3-指定Group）
    pub config: Option<String>,  // 扩展配置（JSON格式，如：{"groupIds":[101,102,103]}）
}

impl SysRoleDataScope {
    /// 获取数据权限范围类型枚举
    pub fn scope_type_enum(&self) -> DataScopeType {
        match self.scope_type {
            0 => DataScopeType::All,
            1 => DataScopeType::CurrentGroup,
            2 => DataScopeType::Personal,
            3 => DataScopeType::SpecifiedGroup,
            _ => DataScopeType::All,
        }
    }
    
    /// 设置数据权限范围类型枚举
    pub fn set_scope_type_enum(&mut self, scope_type: DataScopeType) {
        self.scope_type = scope_type as i32;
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
