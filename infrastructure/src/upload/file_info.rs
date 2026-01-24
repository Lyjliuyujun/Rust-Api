//! 文件信息模型

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 文件大小工具类
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileSize(pub u64);

impl FileSize {
    /// 创建文件大小
    pub fn new(bytes: u64) -> Self {
        Self(bytes)
    }
    
    /// 获取字节数
    pub fn bytes(&self) -> u64 {
        self.0
    }
    
    /// 转换为 KB
    pub fn to_kb(&self) -> f64 {
        self.0 as f64 / 1024.0
    }
    
    /// 转换为 MB
    pub fn to_mb(&self) -> f64 {
        self.0 as f64 / (1024.0 * 1024.0)
    }
    
    /// 转换为 GB
    pub fn to_gb(&self) -> f64 {
        self.0 as f64 / (1024.0 * 1024.0 * 1024.0)
    }
    
    /// 格式化显示
    pub fn to_string(&self) -> String {
        if self.0 < 1024 {
            format!("{} B", self.0)
        } else if self.0 < 1024 * 1024 {
            format!("{:.2} KB", self.to_kb())
        } else if self.0 < 1024 * 1024 * 1024 {
            format!("{:.2} MB", self.to_mb())
        } else {
            format!("{:.2} GB", self.to_gb())
        }
    }
}

impl From<u64> for FileSize {
    fn from(bytes: u64) -> Self {
        Self(bytes)
    }
}

/// 文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    /// 上传路径（物理路径）
    pub upload_path: String,
    
    /// 请求路径（URL路径）
    pub request_path: String,
    
    /// 相对路径
    pub relative_path: String,
    
    /// 原始文件名
    pub file_name: String,
    
    /// 保存文件名
    pub save_name: String,
    
    /// 文件大小
    pub size: FileSize,
    
    /// 文件扩展名
    pub extension: String,
}

impl FileInfo {
    /// 创建文件信息
    pub fn new(file_name: String, size: u64) -> Self {
        let extension = Path::new(&file_name)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_string();
        
        Self {
            upload_path: String::new(),
            request_path: String::new(),
            relative_path: String::new(),
            file_name,
            save_name: String::new(),
            size: FileSize::new(size),
            extension,
        }
    }
    
    /// 获取文件目录（物理路径）
    pub fn file_directory(&self) -> PathBuf {
        Path::new(&self.upload_path)
            .join(&self.relative_path)
    }
    
    /// 获取文件路径（物理路径）
    pub fn file_path(&self) -> PathBuf {
        self.file_directory().join(&self.save_name)
    }
    
    /// 获取文件请求路径（URL路径）
    pub fn file_request_path(&self) -> String {
        format!("{}/{}/{}", 
            self.request_path.trim_end_matches('/'),
            self.relative_path.trim_matches('/'),
            self.save_name
        )
    }
    
    /// 获取文件相对路径
    pub fn file_relative_path(&self) -> String {
        format!("{}/{}", 
            self.relative_path.trim_matches('/'),
            self.save_name
        )
    }
}
