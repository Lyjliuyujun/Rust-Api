//! 系统组织业务模型（直接使用 Diesel 模型）

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_org;

/// 组织类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OrgType {
    #[default]
    #[serde(rename = "0")]
    Department = 0,  // 部门
    #[serde(rename = "1")]
    ProjectGroup = 1,  // 项目组
    #[serde(rename = "2")]
    TemporaryGroup = 2,  // 临时组
}

/// 系统组织业务模型
/// 
/// 直接使用 Diesel 模型，包含完整的审计字段、软删除、乐观锁等
/// 表名：sys_org
/// 支持树形结构（通过 parent_id 实现）
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset, Identifiable)]
#[diesel(table_name = sys_org)]
pub struct SysOrg {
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
    pub parent_id: Option<i64>,  // 父级ID（树形结构）
    pub title: String,  // 名称（最大长度50）
    pub code: Option<String>,  // 编码（最大长度50）
    pub order_index: Option<i32>,  // 排序
    pub description: Option<String>,  // 描述（最大长度500）
    pub opened: Option<bool>,  // 打开状态（默认false）
    pub org_type: i32,  // Group类型（0-部门，1-项目组，2-临时组，默认0）
    pub status: i32,  // 状态（1-启用，0-禁用，默认1）
}

impl SysOrg {
    /// 获取组织类型枚举
    pub fn org_type_enum(&self) -> OrgType {
        match self.org_type {
            0 => OrgType::Department,
            1 => OrgType::ProjectGroup,
            2 => OrgType::TemporaryGroup,
            _ => OrgType::Department,
        }
    }
    
    /// 设置组织类型枚举
    pub fn set_org_type_enum(&mut self, org_type: OrgType) {
        self.org_type = org_type as i32;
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
