//! API权限服务接口定义

use async_trait::async_trait;

/// API权限服务接口
/// 
/// 定义在 Infrastructure 层，由 Application 层实现
#[async_trait]
pub trait IApiPermissionService: Send + Sync {
    /// 验证用户是否具有指定API权限
    /// 
    /// # 参数
    /// - `user_id`: 用户ID
    /// - `api_codes`: API权限编码数组（满足任一即可）
    /// 
    /// # 返回
    /// - `true`: 用户具有权限
    /// - `false`: 用户没有权限
    async fn validate(&self, user_id: i64, api_codes: &[String]) -> shared::Result<bool>;
}
