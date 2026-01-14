# 路由宏使用示例

本文档展示了如何使用 `api-host/src/macros.rs` 中定义的宏来简化 OpenAPI 注解的编写。

> **位置**：`api-host/src/routes/MACROS_EXAMPLES(路由宏使用示例).md`  
> **宏定义**：`api-host/src/macros.rs`  
> **开发指南**：`DEVELOPMENT_GUIDE(开发指导).md` 中的"简化注解（使用宏）"章节

---

## 可用的宏

项目提供了以下宏来简化 OpenAPI 注解：

- `api_get!` - 简化 GET 请求的 OpenAPI 注解
- `api_post!` - 简化 POST 请求的 OpenAPI 注解
- `api_put!` - 简化 PUT 请求的 OpenAPI 注解
- `api_delete!` - 简化 DELETE 请求的 OpenAPI 注解

---

## 使用步骤

### 1. 导入宏

在路由文件顶部导入需要的宏：

```rust
use crate::{api_get, api_post, api_put, api_delete};
```

### 2. 在函数上方使用宏

将宏放在路由处理函数的上方，宏会自动生成完整的 `#[utoipa::path]` 注解。

---

## 使用示例

### 示例1：GET 请求（带路径参数）

```rust
use crate::api_get;
use axum::{Json, extract::Path};
use shared::ApiResult;
use uuid::Uuid;

/// 获取用户信息
/// 
/// 根据用户ID获取用户详细信息
api_get!(
    "/api/users/{id}",
    "users",
    "获取成功",
    param("id", String, "用户ID")
);
pub async fn get_user(
    Path(id): Path<Uuid>,
) -> Json<ApiResult<serde_json::Value>> {
    // 实现逻辑
    Json(ApiResult::success(serde_json::json!({
        "id": id,
        "username": "test"
    })))
}
```

**宏展开后的效果**：

```rust
#[utoipa::path(
    get,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = String, Path, description = "用户ID"),
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 404, description = "资源不存在"),
    ),
)]
pub async fn get_user(...) { ... }
```

---

### 示例2：GET 请求（不带路径参数）

```rust
use crate::api_get;

/// 获取用户列表
api_get!(
    "/api/users",
    "users",
    "获取成功"
);
pub async fn list_users() -> Json<ApiResult<Vec<serde_json::Value>>> {
    // 实现逻辑
}
```

---

### 示例3：POST 请求

```rust
use crate::api_post;
use application::CreateUserCommand;

/// 创建用户
api_post!(
    "/api/users",
    "users",
    "用户创建信息，包含 username, email, password"
);
pub async fn create_user(
    Json(cmd): Json<CreateUserCommand>,
) -> Json<ApiResult<Uuid>> {
    // 实现逻辑
    Json(ApiResult::success(Uuid::new_v4()))
}
```

**宏展开后的效果**：

```rust
#[utoipa::path(
    post,
    path = "/api/users",
    tag = "users",
    request_body(
        content_type = "application/json",
        description = "用户创建信息，包含 username, email, password"
    ),
    responses(
        (status = 200, description = "操作成功"),
    ),
)]
pub async fn create_user(...) { ... }
```

---

### 示例4：PUT 请求（带路径参数和请求体）

```rust
use crate::api_put;
use application::UpdateUserCommand;

/// 更新用户信息
api_put!(
    "/api/users/{id}",
    "users",
    "用户更新信息，包含 username, email",
    param("id", String, "用户ID")
);
pub async fn update_user(
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateUserCommand>,
) -> Json<ApiResult<()>> {
    // 实现逻辑
    Json(ApiResult::success(()))
}
```

---

### 示例5：DELETE 请求

```rust
use crate::api_delete;

/// 删除用户
api_delete!(
    "/api/users/{id}",
    "users",
    "删除成功",
    param("id", String, "用户ID")
);
pub async fn delete_user(
    Path(id): Path<Uuid>,
) -> Json<ApiResult<()>> {
    // 实现逻辑
    Json(ApiResult::success(()))
}
```

---

## 宏 vs 完整注解对比

### 使用宏（推荐）

**优点**：
- ✅ 代码更简洁
- ✅ 减少重复代码
- ✅ 统一响应格式
- ✅ 易于维护

**示例**：

```rust
api_post!(
    "/api/users",
    "users",
    "用户创建信息"
);
pub async fn create_user(Json(cmd): Json<CreateUserCommand>) -> Json<ApiResult<Uuid>> {
    // 实现
}
```

### 使用完整注解

**优点**：
- ✅ 更灵活，可以自定义所有选项
- ✅ 适合复杂场景

**示例**：

```rust
#[utoipa::path(
    post,
    path = "/api/users",
    tag = "users",
    request_body(
        content_type = "application/json",
        description = "用户创建信息"
    ),
    responses(
        (status = 200, description = "操作成功"),
        (status = 400, description = "参数错误"),
    ),
)]
pub async fn create_user(Json(cmd): Json<CreateUserCommand>) -> Json<ApiResult<Uuid>> {
    // 实现
}
```

---

## 宏参数说明

### api_get!

**不带路径参数**：
```rust
api_get!(
    $path:literal,      // 路由路径，如 "/api/users"
    $tag:literal,       // Swagger 分组标签，如 "users"
    $desc:literal       // 成功响应描述，如 "获取成功"
);
```

**带路径参数**：
```rust
api_get!(
    $path:literal,      // 路由路径，如 "/api/users/{id}"
    $tag:literal,       // Swagger 分组标签
    $desc:literal,      // 成功响应描述
    param($param_name:literal, $param_type:ty, $param_desc:literal)  // 路径参数
);
```

### api_post!

```rust
api_post!(
    $path:literal,      // 路由路径
    $tag:literal,       // Swagger 分组标签
    $body_desc:literal  // 请求体描述
);
```

### api_put!

```rust
api_put!(
    $path:literal,      // 路由路径
    $tag:literal,       // Swagger 分组标签
    $body_desc:literal, // 请求体描述
    param($param_name:literal, $param_type:ty, $param_desc:literal)  // 路径参数
);
```

### api_delete!

```rust
api_delete!(
    $path:literal,      // 路由路径
    $tag:literal,       // Swagger 分组标签
    $desc:literal,      // 成功响应描述
    param($param_name:literal, $param_type:ty, $param_desc:literal)  // 路径参数
);
```

---

## 完整示例：用户路由模块

```rust
// api-host/src/routes/user.rs
use axum::{Router, routing::{get, post, put, delete}, Json, extract::Path};
use shared::ApiResult;
use application::{UserService, CreateUserCommand, UpdateUserCommand};
use uuid::Uuid;
use crate::{api_get, api_post, api_put, api_delete};

/// 创建用户
api_post!(
    "/api/users",
    "users",
    "用户创建信息，包含 username, email, password"
);
pub async fn create_user(
    Json(cmd): Json<CreateUserCommand>,
) -> Json<ApiResult<Uuid>> {
    // 实现逻辑
    Json(ApiResult::success(Uuid::new_v4()))
}

/// 获取用户信息
api_get!(
    "/api/users/{id}",
    "users",
    "获取成功",
    param("id", String, "用户ID")
);
pub async fn get_user(
    Path(id): Path<Uuid>,
) -> Json<ApiResult<serde_json::Value>> {
    // 实现逻辑
    Json(ApiResult::success(serde_json::json!({
        "id": id,
        "username": "test"
    })))
}

/// 更新用户信息
api_put!(
    "/api/users/{id}",
    "users",
    "用户更新信息",
    param("id", String, "用户ID")
);
pub async fn update_user(
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateUserCommand>,
) -> Json<ApiResult<()>> {
    // 实现逻辑
    Json(ApiResult::success(()))
}

/// 删除用户
api_delete!(
    "/api/users/{id}",
    "users",
    "删除成功",
    param("id", String, "用户ID")
);
pub async fn delete_user(
    Path(id): Path<Uuid>,
) -> Json<ApiResult<()>> {
    // 实现逻辑
    Json(ApiResult::success(()))
}

/// 注册用户路由
pub fn routes() -> Router {
    Router::new()
        .route("/api/users", post(create_user))
        .route("/api/users/{id}", get(get_user))
        .route("/api/users/{id}", put(update_user))
        .route("/api/users/{id}", delete(delete_user))
}
```

---

## 注意事项

1. **宏必须放在函数上方**：宏会生成属性，必须紧邻函数定义
2. **路径必须匹配**：宏中的 `path` 必须与实际路由路径完全匹配
3. **参数类型**：路径参数类型使用 `String`（utoipa 会自动处理 UUID 等类型）
4. **查看宏定义**：要了解宏的完整实现，请查看 `api-host/src/macros.rs`

---

## 更多信息

- **宏定义文件**：`api-host/src/macros.rs`
- **开发指南**：`DEVELOPMENT_GUIDE.md` 中的"简化注解（使用宏）"章节
- **Swagger 配置**：`CONFIGURATION(配置管理说明).md`
