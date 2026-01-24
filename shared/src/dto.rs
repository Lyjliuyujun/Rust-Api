//! 通用DTO结构定义
//! 
//! 提供统一的输入输出数据结构，包括分页、过滤、输出格式等

use serde::{Deserialize, Serialize};

/// 分页输入参数
#[derive(Debug, Clone, Deserialize, Serialize, utoipa::ToSchema)]
pub struct InputPage {
    /// 页码（从1开始）
    #[serde(default = "default_page")]
    pub page: u32,
    
    /// 每页数量
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_page() -> u32 { 1 }
fn default_page_size() -> u32 { 20 }

impl Default for InputPage {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

impl From<InputPage> for crate::Pagination {
    fn from(input: InputPage) -> Self {
        Self {
            page: input.page,
            page_size: input.page_size,
        }
    }
}

/// 过滤输入参数（通用键值对）
#[derive(Debug, Clone, Deserialize, Serialize, utoipa::ToSchema)]
pub struct InputFilter {
    /// 过滤字段名
    pub field: String,
    
    /// 过滤操作符（eq, ne, gt, gte, lt, lte, like, in, not_in等）
    pub operator: String,
    
    /// 过滤值（JSON格式，支持多种类型）
    pub value: serde_json::Value,
}

/// 实体输出（单个实体）
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct OutputEntity<T> {
    /// 实体数据
    pub data: T,
}

impl<T> OutputEntity<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }
}

/// 分页输出
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct OutputPage<T> {
    /// 数据列表
    pub items: Vec<T>,
    
    /// 总记录数
    pub total: u64,
    
    /// 当前页码
    pub page: u32,
    
    /// 每页数量
    pub page_size: u32,
    
    /// 总页数
    pub total_pages: u32,
}

impl<T> OutputPage<T> {
    pub fn new(items: Vec<T>, total: u64, page: u32, page_size: u32) -> Self {
        let total_pages = if page_size > 0 {
            ((total as f64) / (page_size as f64)).ceil() as u32
        } else {
            0
        };
        
        Self {
            items,
            total,
            page,
            page_size,
            total_pages,
        }
    }
}

impl<T> From<crate::PaginatedResponse<T>> for OutputPage<T> {
    fn from(response: crate::PaginatedResponse<T>) -> Self {
        let total_pages = if response.page_size > 0 {
            ((response.total as f64) / (response.page_size as f64)).ceil() as u32
        } else {
            0
        };
        
        Self {
            items: response.items,
            total: response.total,
            page: response.page,
            page_size: response.page_size,
            total_pages,
        }
    }
}

/// 输出格式（列表，不分页）
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct OutputFormat<T> {
    /// 数据列表
    pub items: Vec<T>,
    
    /// 记录总数
    pub count: usize,
}

impl<T> OutputFormat<T> {
    pub fn new(items: Vec<T>) -> Self {
        let count = items.len();
        Self { items, count }
    }
}

/// 批量操作输入
#[derive(Debug, Clone, Deserialize, Serialize, utoipa::ToSchema)]
pub struct BatchInput {
    /// 要操作的ID列表
    pub ids: Vec<i64>,
}

/// 批量删除输入（支持物理删除和软删除）
#[derive(Debug, Clone, Deserialize, Serialize, utoipa::ToSchema)]
pub struct BatchDeleteInput {
    /// 要删除的ID列表
    pub ids: Vec<i64>,
    
    /// 是否物理删除（true=物理删除，false=软删除）
    #[serde(default)]
    pub physical: bool,
}

// OpenAPI Schema 具体类型（用于 components(schemas(...)) 注册）
// 由于 utoipa 不支持在 schemas 中直接使用泛型，我们需要创建具体的包装类型

/// 实体输出（用于 OpenAPI Schema）
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct OutputEntityValue {
    /// 实体数据
    pub data: serde_json::Value,
}

impl From<OutputEntity<serde_json::Value>> for OutputEntityValue {
    fn from(entity: OutputEntity<serde_json::Value>) -> Self {
        Self { data: entity.data }
    }
}

impl From<OutputEntityValue> for OutputEntity<serde_json::Value> {
    fn from(entity: OutputEntityValue) -> Self {
        Self { data: entity.data }
    }
}

/// 分页输出（用于 OpenAPI Schema）
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct OutputPageValue {
    /// 数据列表
    pub items: Vec<serde_json::Value>,
    
    /// 总记录数
    pub total: u64,
    
    /// 当前页码
    pub page: u32,
    
    /// 每页数量
    pub page_size: u32,
    
    /// 总页数
    pub total_pages: u32,
}

impl From<OutputPage<serde_json::Value>> for OutputPageValue {
    fn from(page: OutputPage<serde_json::Value>) -> Self {
        Self {
            items: page.items,
            total: page.total,
            page: page.page,
            page_size: page.page_size,
            total_pages: page.total_pages,
        }
    }
}

impl From<OutputPageValue> for OutputPage<serde_json::Value> {
    fn from(page: OutputPageValue) -> Self {
        Self {
            items: page.items,
            total: page.total,
            page: page.page,
            page_size: page.page_size,
            total_pages: page.total_pages,
        }
    }
}

/// 输出格式（用于 OpenAPI Schema）
#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct OutputFormatValue {
    /// 数据列表
    pub items: Vec<serde_json::Value>,
    
    /// 记录总数
    pub count: usize,
}

impl From<OutputFormat<serde_json::Value>> for OutputFormatValue {
    fn from(format: OutputFormat<serde_json::Value>) -> Self {
        Self {
            items: format.items,
            count: format.count,
        }
    }
}

impl From<OutputFormatValue> for OutputFormat<serde_json::Value> {
    fn from(format: OutputFormatValue) -> Self {
        Self {
            items: format.items,
            count: format.count,
        }
    }
}
