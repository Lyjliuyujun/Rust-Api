use std::sync::Arc;
use shared::Result;
use infrastructure::models::SysUser;
use infrastructure::{SysUserRepository, JwtService};
use shared::PasswordService;
use super::super::base_service::{IBaseService, BaseService};

/// 登录请求
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// 登录响应
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,  // 过期时间（秒）
    pub user: UserInfoResponse,
}

/// 刷新Token请求
#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

/// 刷新Token响应
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct RefreshTokenResponse {
    pub access_token: String,
    pub expires_in: i64,  // 过期时间（秒）
}

/// 用户信息响应
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct UserInfoResponse {
    pub id: i64,
    pub username: String,
    pub name: Option<String>,
    pub email: Option<String>,
    pub mobile: Option<String>,
    pub org_id: i64,
    pub nick_name: Option<String>,
    pub avatar: Option<String>,
    pub user_type: i32,
    pub enabled: bool,
}

/// 认证服务
/// 
/// 实现 `IBaseService` trait，提供缓存等通用能力
pub struct AuthService {
    user_repo: Arc<dyn SysUserRepository>,
    password_service: Arc<dyn PasswordService>,
    jwt_service: Arc<JwtService>,
    base_service: BaseService,
}

impl AuthService {
    pub fn new(
        user_repo: Arc<dyn SysUserRepository>,
        password_service: Arc<dyn PasswordService>,
        jwt_service: Arc<JwtService>,
    ) -> Self {
        Self {
            user_repo,
            password_service,
            jwt_service,
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<infrastructure::CacheService> {
        self.base_service.get_cache()
    }
    
    /// 用户登录
    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse> {
        // 查找用户
        let user = self.user_repo
            .find_by_username(&req.username)
            .await?
            .ok_or(shared::AppError::Unauthorized)?;
        
        // 验证密码
        let is_valid = self.password_service
            .verify_password(&req.password, &user.password)
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("密码验证失败: {}", e)))?;
        
        if !is_valid {
            return Err(shared::AppError::Unauthorized);
        }
        
        // 检查用户是否启用
        if !user.enabled {
            return Err(shared::AppError::Business("用户已被禁用".to_string()));
        }
        
        // 获取用户角色（TODO: 从关联表查询，暂时使用空列表）
        let roles = vec![];
        
        // 生成 Token
        let access_token = self.jwt_service
            .generate_access_token(
                user.id,
                &user.username,
                user.name.as_deref(),
                user.user_type,
                roles,
            )
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成 Token 失败: {}", e)))?;
        
        let refresh_token = self.jwt_service
            .generate_refresh_token(user.id, &user.username)
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成 Refresh Token 失败: {}", e)))?;
        
        // 构建响应
        let user_info = UserInfoResponse {
            id: user.id,
            username: user.username,
            name: user.name,
            email: user.email,
            mobile: user.mobile,
            org_id: user.org_id,
            nick_name: user.nick_name,
            avatar: user.avatar,
            user_type: user.user_type,
            enabled: user.enabled,
        };
        
        Ok(LoginResponse {
            access_token,
            refresh_token,
            expires_in: 120 * 60,  // 2小时（秒）
            user: user_info,
        })
    }
    
    /// 刷新 Token
    pub async fn refresh_token(&self, req: RefreshTokenRequest) -> Result<RefreshTokenResponse> {
        // 验证 Refresh Token
        let claims = self.jwt_service
            .verify_token(&req.refresh_token)
            .map_err(|_| shared::AppError::Unauthorized)?;
        
        // 查找用户
        let user_id = claims.sub.parse::<i64>()
            .map_err(|_| shared::AppError::Internal(anyhow::anyhow!("解析用户ID失败")))?;
        
        let user = self.user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound("用户不存在".to_string()))?;
        
        // 检查用户是否启用
        if !user.enabled {
            return Err(shared::AppError::Business("用户已被禁用".to_string()));
        }
        
        // 获取用户角色（TODO: 从关联表查询，暂时使用空列表）
        let roles = vec![];
        
        // 生成新的 Access Token
        let access_token = self.jwt_service
            .generate_access_token(
                user.id,
                &user.username,
                user.name.as_deref(),
                user.user_type,
                roles,
            )
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成 Token 失败: {}", e)))?;
        
        Ok(RefreshTokenResponse {
            access_token,
            expires_in: 120 * 60,  // 2小时（秒）
        })
    }
    
    /// 获取用户信息
    pub async fn get_user_info(&self, user_id: i64) -> Result<UserInfoResponse> {
        let user = self.user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound("用户不存在".to_string()))?;
        
        Ok(UserInfoResponse {
            id: user.id,
            username: user.username,
            name: user.name,
            email: user.email,
            mobile: user.mobile,
            org_id: user.org_id,
            nick_name: user.nick_name,
            avatar: user.avatar,
            user_type: user.user_type,
            enabled: user.enabled,
        })
    }
}

impl IBaseService for AuthService {
    fn cache(&self) -> Option<Arc<infrastructure::CacheService>> {
        Some(self.base_service.get_cache())
    }
}
