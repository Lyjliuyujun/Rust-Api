//! 文件上传工具实现

use async_trait::async_trait;
use std::path::PathBuf;
use std::fs;
use tokio::io::AsyncWriteExt;
use tokio::fs::File as TokioFile;
use shared::Result;
use crate::upload::{FileInfo, FileSize};
use crate::config::UploadConfig;
use shared::snowflake::generate_snowflake_id;

/// 上传工具接口
#[async_trait]
pub trait IUploadTool: Send + Sync {
    /// 上传头像
    async fn upload_avatar(&self, file_name: String, content: Vec<u8>, content_type: Option<String>) -> Result<FileInfo>;
    
    /// 上传文件
    async fn upload_file(&self, file_name: String, content: Vec<u8>, content_type: Option<String>, args: Option<serde_json::Value>) -> Result<FileInfo>;
}

/// 上传工具实现（本地文件上传）
pub struct UploadTool {
    config: UploadConfig,
}

impl UploadTool {
    pub fn new(config: UploadConfig) -> Self {
        Self { config }
    }
    
    /// 验证文件类型
    fn validate_content_type(&self, content_type: Option<&str>, allowed_types: &[String]) -> Result<()> {
        if let Some(ct) = content_type {
            if !allowed_types.iter().any(|t| t == ct) {
                return Err(shared::AppError::Business(format!("不支持的文件类型: {}", ct)));
            }
        }
        Ok(())
    }
    
    /// 验证文件大小
    fn validate_file_size(&self, size: u64, max_size: u64) -> Result<()> {
        if size > max_size {
            return Err(shared::AppError::Business(format!(
                "文件过大，最大：{}，当前文件大小：{}",
                FileSize::new(max_size).to_string(),
                FileSize::new(size).to_string()
            )));
        }
        Ok(())
    }
    
    /// 保存文件
    async fn save_file(&self, content: Vec<u8>, file_path: PathBuf) -> Result<()> {
        // 确保目录存在
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("创建目录失败: {}", e)))?;
        }
        
        // 写入文件
        let mut file = TokioFile::create(&file_path)
            .await
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("创建文件失败: {}", e)))?;
        
        file.write_all(&content)
            .await
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("写入文件失败: {}", e)))?;
        
        file.flush()
            .await
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("刷新文件失败: {}", e)))?;
        
        Ok(())
    }
    
    /// 格式化路径（支持占位符）
    fn format_path(&self, format: Option<&str>, date_format: Option<&str>, args: Option<&serde_json::Value>) -> String {
        let mut path = String::new();
        
        // 日期格式
        if let Some(df) = date_format {
            let now = chrono::Utc::now();
            let date_str = match df {
                "yyyy/MM/dd" => now.format("%Y/%m/%d").to_string(),
                "yyyy-MM-dd" => now.format("%Y-%m-%d").to_string(),
                _ => now.format("%Y/%m/%d").to_string(),
            };
            path.push_str(&date_str);
        }
        
        // 格式化字符串
        if let Some(fmt) = format {
            let mut formatted = fmt.to_string();
            
            // 替换占位符
            if let Some(args) = args {
                if let Some(obj) = args.as_object() {
                    for (key, value) in obj {
                        let placeholder = format!("{{{}}}", key);
                        let value_str = value.as_str()
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| value.to_string());
                        formatted = formatted.replace(&placeholder, &value_str);
                    }
                }
            }
            
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str(&formatted);
        }
        
        path
    }
}

#[async_trait]
impl IUploadTool for UploadTool {
    async fn upload_avatar(&self, file_name: String, content: Vec<u8>, content_type: Option<String>) -> Result<FileInfo> {
        let size = content.len() as u64;
        
        // 验证文件大小
        self.validate_file_size(size, self.config.avatar.max_size)?;
        
        // 验证文件类型
        self.validate_content_type(content_type.as_deref(), &self.config.avatar.content_types)?;
        
        // 创建文件信息
        let mut file_info = FileInfo::new(file_name, size);
        file_info.upload_path = self.config.avatar.upload_path.clone();
        file_info.request_path = self.config.avatar.request_path.clone();
        file_info.relative_path = "system".to_string();
        
        // 生成保存文件名（使用雪花ID）
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        file_info.save_name = format!("{}.{}", id, file_info.extension);
        
        // 保存文件
        let file_path = file_info.file_path();
        self.save_file(content, file_path).await?;
        
        Ok(file_info)
    }
    
    async fn upload_file(&self, file_name: String, content: Vec<u8>, content_type: Option<String>, args: Option<serde_json::Value>) -> Result<FileInfo> {
        let size = content.len() as u64;
        
        // 验证文件大小
        self.validate_file_size(size, self.config.attachment.max_size)?;
        
        // 验证文件类型
        self.validate_content_type(content_type.as_deref(), &self.config.attachment.content_types)?;
        
        // 创建文件信息
        let mut file_info = FileInfo::new(file_name, size);
        file_info.upload_path = self.config.attachment.upload_path.clone();
        file_info.request_path = self.config.attachment.request_path.clone();
        
        // 格式化相对路径
        file_info.relative_path = self.format_path(
            self.config.attachment.format.as_deref(),
            self.config.attachment.date_time_format.as_deref(),
            args.as_ref(),
        );
        
        // 生成保存文件名（使用雪花ID）
        let id = generate_snowflake_id()
            .map_err(|e| shared::AppError::Internal(anyhow::anyhow!("生成雪花ID失败: {}", e)))? as i64;
        file_info.save_name = format!("{}.{}", id, file_info.extension);
        
        // 保存文件
        let file_path = file_info.file_path();
        self.save_file(content, file_path).await?;
        
        Ok(file_info)
    }
}
