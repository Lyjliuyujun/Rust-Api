use thiserror::Error;

/// 应用错误类型
#[derive(Error, Debug)]
pub enum AppError {
    #[error("数据库错误: {0}")]
    Database(String),
    
    #[error("业务错误: {0}")]
    Business(String),
    
    #[error("未授权")]
    Unauthorized,
    
    #[error("资源未找到: {0}")]
    NotFound(String),
    
    #[error("参数验证失败: {0}")]
    Validation(String),
    
    #[error("内部错误: {0}")]
    Internal(#[from] anyhow::Error),
    
    #[error("序列化错误: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Redis错误: {0}")]
    Redis(#[from] redis::RedisError),
}

/// 结果类型别名
pub type Result<T> = std::result::Result<T, AppError>;

impl AppError {
    /// 获取HTTP状态码
    pub fn status_code(&self) -> u16 {
        match self {
            AppError::Unauthorized => 401,
            AppError::NotFound(_) => 404,
            AppError::Validation(_) => 400,
            AppError::Business(_) => 400,
            AppError::Database(_) => 500,
            _ => 500,
        }
    }
}
