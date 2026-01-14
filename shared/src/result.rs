use serde::Serialize;
use crate::error::AppError;

/// API统一响应格式
#[derive(Debug, Serialize)]
pub struct ApiResult<T> {
    pub code: u16,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T> ApiResult<T> {
    pub fn success(data: T) -> Self {
        Self {
            code: 200,
            message: "success".to_string(),
            data: Some(data),
        }
    }
    
    pub fn error(code: u16, message: String) -> Self {
        Self {
            code,
            message,
            data: None,
        }
    }
    
    pub fn from_error(error: &AppError) -> Self {
        Self {
            code: error.status_code(),
            message: error.to_string(),
            data: None,
        }
    }
}
