//! 登录日志实体
//! 
//! 注意：继承 BaseEntityCreate（仅包含创建相关字段，不可更新）

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_login_log;

/// 登录日志
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, Identifiable)]
#[diesel(table_name = sys_login_log)]
pub struct SysLoginLog {
    // BaseEntityCreate 字段（仅创建相关字段，不可更新）
    pub id: i64,
    pub created_user_id: Option<i64>,
    pub created_user_name: Option<String>,
    pub created_time: Option<chrono::DateTime<chrono::Utc>>,
    
    // 业务字段
    /// 姓名
    pub name: Option<String>,
    /// IP地址
    pub ip: Option<String>,
    /// 浏览器
    pub browser: Option<String>,
    /// 操作系统
    pub os: Option<String>,
    /// 设备
    pub device: Option<String>,
    /// 浏览器信息
    pub browser_info: Option<String>,
    /// 耗时（毫秒）
    pub elapsed_milliseconds: i64,
    /// 操作状态
    pub status: bool,
    /// 操作消息
    pub msg: Option<String>,
    /// 操作结果
    pub result: Option<String>,
}
