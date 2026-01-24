//! 认证相关类型定义

use serde::{Deserialize, Serialize};

/// 用户上下文信息（从 JWT Token 中提取）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserContext {
    /// 用户ID
    pub user_id: i64,
    /// 用户名
    pub username: String,
    /// 用户姓名
    pub name: Option<String>,
    /// 用户类型
    pub user_type: i32,
    /// 角色列表
    pub roles: Vec<String>,
}

impl UserContext {
    /// 创建用户上下文
    pub fn new(
        user_id: i64,
        username: String,
        name: Option<String>,
        user_type: i32,
        roles: Vec<String>,
    ) -> Self {
        Self {
            user_id,
            username,
            name,
            user_type,
            roles,
        }
    }
}
