use axum::{
    Router, routing::post,
    extract::{State, Multipart},
    Json,
};
use shared::ApiResult;
use infrastructure::{UploadTool, IUploadTool, FileInfo};
use crate::state::AppState;

/// 上传头像
#[utoipa::path(
    post,
    path = "/api/upload/avatar",
    tag = "upload",
    request_body(content = String, content_type = "multipart/form-data"),
    responses(
        (status = 200, description = "上传成功"),
        (status = 400, description = "上传失败"),
    ),
)]
pub async fn upload_avatar(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Json<ApiResult<FileInfo>> {
    let mut file_name = String::new();
    let mut content = Vec::new();
    let mut content_type = None;
    
    // 解析 multipart 数据
    while let Some(field) = match multipart.next_field().await {
        Ok(Some(field)) => Some(field),
        Ok(None) => None,
        Err(e) => {
            tracing::error!("解析 multipart 失败: {}", e);
            return Json(ApiResult::error(400, format!("解析上传数据失败: {}", e)));
        }
    } {
        let name = field.name().unwrap_or("");
        
        if name == "file" || name == "avatar" {
            if let Some(name_str) = field.file_name() {
                file_name = name_str.to_string();
            }
            
            if let Some(ct) = field.content_type() {
                content_type = Some(ct.to_string());
            }
            
            let data = match field.bytes().await {
                Ok(data) => data,
                Err(e) => {
                    tracing::error!("读取文件数据失败: {}", e);
                    return Json(ApiResult::error(400, format!("读取文件数据失败: {}", e)));
                }
            };
            
            content = data.to_vec();
        }
    }
    
    if file_name.is_empty() || content.is_empty() {
        return Json(ApiResult::error(400, "文件不能为空".to_string()));
    }
    
    // 创建上传工具（从配置中获取）
    let config = match infrastructure::load_config() {
        Ok(config) => config,
        Err(e) => {
            tracing::error!("加载配置失败: {}", e);
            return Json(ApiResult::error(500, "服务器内部错误".to_string()));
        }
    };
    
    let upload_tool = UploadTool::new(config.upload);
    
    // 上传文件
    match upload_tool.upload_avatar(file_name, content, content_type).await {
        Ok(file_info) => Json(ApiResult::success(file_info)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 上传文件
#[utoipa::path(
    post,
    path = "/api/upload/file",
    tag = "upload",
    request_body(content = String, content_type = "multipart/form-data"),
    responses(
        (status = 200, description = "上传成功"),
        (status = 400, description = "上传失败"),
    ),
)]
pub async fn upload_file(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Json<ApiResult<FileInfo>> {
    let mut file_name = String::new();
    let mut content = Vec::new();
    let mut content_type = None;
    let mut args = None::<serde_json::Value>;
    
    // 解析 multipart 数据
    while let Some(field) = match multipart.next_field().await {
        Ok(Some(field)) => Some(field),
        Ok(None) => None,
        Err(e) => {
            tracing::error!("解析 multipart 失败: {}", e);
            return Json(ApiResult::error(400, format!("解析上传数据失败: {}", e)));
        }
    } {
        let name = field.name().unwrap_or("");
        
        if name == "file" {
            if let Some(name_str) = field.file_name() {
                file_name = name_str.to_string();
            }
            
            if let Some(ct) = field.content_type() {
                content_type = Some(ct.to_string());
            }
            
            let data = match field.bytes().await {
                Ok(data) => data,
                Err(e) => {
                    tracing::error!("读取文件数据失败: {}", e);
                    return Json(ApiResult::error(400, format!("读取文件数据失败: {}", e)));
                }
            };
            
            content = data.to_vec();
        } else if name == "args" {
            // 解析额外参数（JSON格式）
            let text = match field.text().await {
                Ok(text) => text,
                Err(e) => {
                    tracing::error!("读取参数失败: {}", e);
                    return Json(ApiResult::error(400, format!("读取参数失败: {}", e)));
                }
            };
            
            args = serde_json::from_str(&text).ok();
        }
    }
    
    if file_name.is_empty() || content.is_empty() {
        return Json(ApiResult::error(400, "文件不能为空".to_string()));
    }
    
    // 创建上传工具（从配置中获取）
    let config = match infrastructure::load_config() {
        Ok(config) => config,
        Err(e) => {
            tracing::error!("加载配置失败: {}", e);
            return Json(ApiResult::error(500, "服务器内部错误".to_string()));
        }
    };
    
    let upload_tool = UploadTool::new(config.upload);
    
    // 上传文件
    match upload_tool.upload_file(file_name, content, content_type, args).await {
        Ok(file_info) => Json(ApiResult::success(file_info)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册上传路由
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/upload/avatar", post(upload_avatar))
        .route("/api/upload/file", post(upload_file))
}
