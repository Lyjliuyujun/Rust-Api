//! 系统资源业务模型（直接使用 Diesel 模型）

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_resource;

/// 资源类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ResourceType {
    #[default]
    #[serde(rename = "1")]
    Group = 1,  // 分组
    #[serde(rename = "2")]
    Menu = 2,  // 菜单
    #[serde(rename = "3")]
    Ability = 3,  // 能力（权限点）
}

/// ICON呈现方式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ResourceIconType {
    #[default]
    #[serde(rename = "0")]
    IconFont = 0,  // 图标字体
    #[serde(rename = "1")]
    Image = 1,  // 图片
    #[serde(rename = "2")]
    Component = 2,  // 组件
}

/// 系统资源业务模型
/// 
/// 直接使用 Diesel 模型，包含完整的审计字段、软删除、乐观锁等
/// 表名：sys_resource
/// 支持树形结构（通过 parent_id 实现）
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Insertable, AsChangeset, Identifiable)]
#[diesel(table_name = sys_resource)]
pub struct SysResource {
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
    pub code: String,  // 资源CODE（唯一标识）
    pub title: String,  // 资源名称
    pub description: Option<String>,  // 资源描述
    pub resource_type: i32,  // 资源类型（枚举：Group=1, Menu=2, Ability=3）
    pub parent_id: Option<i64>,  // 父级ID（树形结构）
    pub opened: Option<bool>,  // 是否默认展开（分组类型独有）
    pub path: Option<String>,  // SPA视图组件路由Path
    pub link: Option<String>,  // 外部链接地址
    pub view_cache: bool,  // 视图组件是否启用缓存
    pub icon: Option<String>,  // ICON
    pub icon_type: i32,  // ICON呈现方式（枚举：IconFont=0, Image=1, Component=2）
    pub icon_color: Option<String>,  // ICON主色
    pub icon_background: Option<String>,  // ICON背景
    pub icon_padding: Option<String>,  // ICON内边距
    pub icon_size: Option<String>,  // 桌面磁贴尺寸（默认"1x1"）
    pub hide_label: bool,  // 是否隐藏标题（默认false）
    pub disable_drag: bool,  // 是否禁止拖拽（默认false）
    pub order_index: Option<i32>,  // 排序（默认0）
    pub is_hidden: bool,  // 隐藏（默认false）
    pub new_window: bool,  // 是否在新窗口中打开（默认false）
    pub show_in_dock: bool,  // 是否在Dock显示（默认false）
    pub dock_group: Option<String>,  // Dock分组标识（默认"default"）
    pub desktop_group: Option<String>,  // 桌面页标识（默认"default"）
    pub desktop_order: Option<i32>,  // 桌面页内排序（默认0）
}

impl SysResource {
    /// 获取资源类型枚举
    pub fn resource_type_enum(&self) -> ResourceType {
        match self.resource_type {
            1 => ResourceType::Group,
            2 => ResourceType::Menu,
            3 => ResourceType::Ability,
            _ => ResourceType::Group,
        }
    }
    
    /// 设置资源类型枚举
    pub fn set_resource_type_enum(&mut self, resource_type: ResourceType) {
        self.resource_type = resource_type as i32;
    }
    
    /// 获取ICON类型枚举
    pub fn icon_type_enum(&self) -> ResourceIconType {
        match self.icon_type {
            0 => ResourceIconType::IconFont,
            1 => ResourceIconType::Image,
            2 => ResourceIconType::Component,
            _ => ResourceIconType::IconFont,
        }
    }
    
    /// 设置ICON类型枚举
    pub fn set_icon_type_enum(&mut self, icon_type: ResourceIconType) {
        self.icon_type = icon_type as i32;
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
