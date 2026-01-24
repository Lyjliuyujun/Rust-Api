use serde::Deserialize;

/// 文件上传配置
#[derive(Debug, Deserialize, Clone)]
pub struct FileUploadConfig {
    /// 上传路径（物理路径）
    #[serde(default = "default_upload_path")]
    pub upload_path: String,
    
    /// 请求路径（URL路径）
    #[serde(default = "default_request_path")]
    pub request_path: String,
    
    /// 最大文件大小（字节）
    #[serde(default = "default_max_size")]
    pub max_size: u64,
    
    /// 最大允许上传个数（-1表示不限制）
    #[serde(default = "default_limit")]
    pub limit: i32,
    
    /// 允许的文件类型（MIME类型列表）
    #[serde(default = "default_content_types")]
    pub content_types: Vec<String>,
}

/// 附件上传配置
#[derive(Debug, Deserialize, Clone)]
pub struct AttachmentUploadConfig {
    /// 上传路径（物理路径）
    #[serde(default = "default_upload_path")]
    pub upload_path: String,
    
    /// 请求路径（URL路径）
    #[serde(default = "default_request_path")]
    pub request_path: String,
    
    /// 最大文件大小（字节）
    #[serde(default = "default_max_size")]
    pub max_size: u64,
    
    /// 最大允许上传个数（-1表示不限制）
    #[serde(default = "default_limit")]
    pub limit: i32,
    
    /// 允许的文件类型（MIME类型列表）
    #[serde(default = "default_content_types")]
    pub content_types: Vec<String>,
    
    /// 路径格式（支持占位符，如：{userId}、{date}）
    #[serde(default)]
    pub format: Option<String>,
    
    /// 路径日期格式（如：yyyy/MM/dd）
    #[serde(default)]
    pub date_time_format: Option<String>,
}

/// 上传配置
#[derive(Debug, Deserialize, Clone)]
pub struct UploadConfig {
    #[serde(default)]
    pub avatar: FileUploadConfig,
    
    #[serde(default)]
    pub attachment: AttachmentUploadConfig,
}

impl Default for FileUploadConfig {
    fn default() -> Self {
        Self {
            upload_path: default_upload_path(),
            request_path: default_request_path(),
            max_size: default_max_size(),
            limit: default_limit(),
            content_types: default_content_types(),
        }
    }
}

impl Default for AttachmentUploadConfig {
    fn default() -> Self {
        Self {
            upload_path: default_upload_path(),
            request_path: default_request_path(),
            max_size: default_max_size(),
            limit: default_limit(),
            content_types: default_content_types(),
            format: None,
            date_time_format: Some("yyyy/MM/dd".to_string()),
        }
    }
}

impl Default for UploadConfig {
    fn default() -> Self {
        Self {
            avatar: FileUploadConfig::default(),
            attachment: AttachmentUploadConfig::default(),
        }
    }
}

fn default_upload_path() -> String {
    "upload".to_string()
}

fn default_request_path() -> String {
    "/upload".to_string()
}

fn default_max_size() -> u64 {
    10 * 1024 * 1024  // 10MB
}

fn default_limit() -> i32 {
    -1  // 不限制
}

fn default_content_types() -> Vec<String> {
    vec![
        "image/jpeg".to_string(),
        "image/png".to_string(),
        "image/gif".to_string(),
        "application/pdf".to_string(),
        "application/msword".to_string(),
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document".to_string(),
    ]
}
