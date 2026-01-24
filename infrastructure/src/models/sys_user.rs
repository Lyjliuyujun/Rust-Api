//! 系统用户业务模型（直接使用 Diesel 模型）

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_user;

/// 用户状态枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserStatus {
    #[serde(rename = "2")]
    WaitChangePassword = 2,
    #[serde(rename = "3")]
    WaitActive = 3,
}

/// 用户类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UserType {
    #[default]
    #[serde(rename = "DefaultUser")]
    DefaultUser,
}

/// 系统用户业务模型
/// 
/// 直接使用 Diesel 模型，包含完整的审计字段、软删除、乐观锁等
/// 表名：sys_user
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset, Identifiable)]
#[diesel(table_name = sys_user)]
pub struct SysUser {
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
    pub username: String,
    pub password: String,
    pub name: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
    pub org_id: i64,
    pub nick_name: Option<String>,
    pub avatar: Option<String>,
    pub status: Option<i32>,
    pub user_type: i32,
    pub enabled: bool,
}

impl SysUser {
    /// 获取用户状态枚举
    pub fn status_enum(&self) -> Option<UserStatus> {
        self.status.map(|s| match s {
            2 => UserStatus::WaitChangePassword,
            3 => UserStatus::WaitActive,
            _ => UserStatus::WaitChangePassword,
        })
    }
    
    /// 设置用户状态枚举
    pub fn set_status_enum(&mut self, status: Option<UserStatus>) {
        self.status = status.map(|s| s as i32);
    }
    
    /// 获取用户类型枚举
    pub fn user_type_enum(&self) -> UserType {
        match self.user_type {
            0 => UserType::DefaultUser,
            _ => UserType::DefaultUser,
        }
    }
    
    /// 设置用户类型枚举
    pub fn set_user_type_enum(&mut self, user_type: UserType) {
        self.user_type = user_type as i32;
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
