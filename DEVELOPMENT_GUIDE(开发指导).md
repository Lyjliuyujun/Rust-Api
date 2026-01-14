# Rust-Api 项目开发指导文档

> **目标读者**：本文档面向所有开发人员，包括没有Rust开发经验的开发者。文档将详细说明如何在当前项目框架下进行开发。

---

## 目录

1. [项目架构概述](#项目架构概述)
2. [各模块职责详解](#各模块职责详解)
3. [模块间依赖关系](#模块间依赖关系)
4. [开发新业务功能完整流程](#开发新业务功能完整流程)
5. [开发工具类](#开发工具类)
6. [开发中间件](#开发中间件)
7. [路由开发详解](#路由开发详解)
8. [Swagger/OpenAPI 文档](#swaggeropenapi-文档)
9. [关键注意事项](#关键注意事项)
10. [配置和生效方法](#配置和生效方法)
11. [常见问题解答](#常见问题解答)

---

## 项目架构概述

### 项目结构

```
Rust-Api/
├── Cargo.toml              # 工作空间配置文件
├── shared/                  # 共享模块（接口定义、类型、错误处理）
├── domain/                  # 领域模型层（业务实体、领域规则）
├── application/             # 应用服务层（业务流程编排）
├── infrastructure/         # 基础设施层（数据库、缓存、工具实现）
└── api-host/                # API入口（HTTP服务、路由、中间件）
```

### 架构设计原则

1. **分层架构**：清晰的层次划分，上层依赖下层
2. **依赖倒置**：上层定义接口（trait），下层实现接口
3. **单一职责**：每个模块职责单一，边界清晰
4. **依赖注入**：通过构造函数注入依赖，便于测试

---

## 各模块职责详解

### 1. shared（共享模块）

**职责**：定义共享的类型、接口、错误处理、响应格式

**位置**：`shared/src/`

**主要文件**：
- `error.rs` - 统一错误类型定义
- `types.rs` - 共享类型定义（如UserId、OrderId）
- `result.rs` - API统一响应格式
- `crypto.rs` - 密码服务接口定义（trait）

**关键点**：
- ✅ 不包含业务逻辑
- ✅ 定义接口（trait），不实现具体逻辑
- ✅ 可以被所有其他模块依赖
- ✅ 不依赖业务模块（domain、application等）

**示例代码结构**：
```rust
// shared/src/error.rs
pub enum AppError { ... }

// shared/src/crypto.rs
pub trait PasswordService: Send + Sync {
    async fn hash_password(&self, password: &str) -> Result<String>;
    async fn verify_password(&self, password: &str, hash: &str) -> Result<bool>;
}
```

---

### 2. domain（领域模型层）

**职责**：定义业务领域模型和领域规则

**位置**：`domain/src/`

**主要文件**：
- `user.rs` - 用户领域模型
- `order.rs` - 订单领域模型（含状态流转规则）
- `events.rs` - 领域事件定义

**关键点**：
- ✅ 包含业务规则和领域逻辑
- ✅ 不依赖基础设施（数据库、缓存等）
- ✅ 实体方法应该是纯函数，不包含副作用
- ✅ 状态流转规则应该在实体内部定义

**示例代码结构**：
```rust
// domain/src/user.rs
pub struct User {
    pub id: UserId,
    pub username: String,
    // ...
}

impl User {
    pub fn new(...) -> Self { ... }
}

// domain/src/order.rs
impl Order {
    pub fn transition_to(self, new_status: OrderStatus) -> Result<Self> {
        // 领域规则验证
        self.validate_transition(new_status)?;
        // ...
    }
}
```

---

### 3. application（应用服务层）

**职责**：实现业务流程编排，协调领域模型和基础设施

**位置**：`application/src/`

**主要文件**：
- `repository.rs` - Repository接口定义（UserRepository、OrderRepository trait）
- `user_service.rs` - 用户服务
- `order_service.rs` - 订单服务

**关键点**：
- ✅ 不包含核心业务规则（规则在domain层）
- ✅ 负责流程编排和事务管理
- ✅ 通过依赖注入获取Repository和工具服务
- ✅ 方法应该是异步的（async fn）

**示例代码结构**：
```rust
// application/src/user_service.rs
pub struct UserService {
    user_repo: Arc<dyn UserRepository>,
    password_service: Arc<dyn PasswordService>,
}

impl UserService {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        password_service: Arc<dyn PasswordService>,
    ) -> Self { ... }
    
    pub async fn create_user(&self, cmd: CreateUserCommand) -> Result<UserId> {
        // 1. 业务规则验证（调用domain方法）
        // 2. 调用Repository保存
        // 3. 发布领域事件（可选）
    }
}
```

---

### 4. infrastructure（基础设施层）

**职责**：提供技术基础设施的具体实现

**位置**：`infrastructure/src/`

**主要文件**：
- `config.rs` - 配置管理
- `logging.rs` - 日志初始化
- `database.rs` - 数据库连接池
- `cache.rs` - 缓存服务实现
- `crypto.rs` - 密码服务实现
- `http_client.rs` - HTTP客户端
- `repository_impl.rs` - Repository具体实现

**关键点**：
- ✅ 实现shared模块定义的接口
- ✅ 包含所有技术细节（数据库操作、缓存操作等）
- ✅ 不包含业务逻辑

**示例代码结构**：
```rust
// infrastructure/src/repository_impl.rs
pub struct SqlxUserRepository {
    pool: Arc<DatabasePool>,
}

#[async_trait]
impl UserRepository for SqlxUserRepository {
    async fn save(&self, user: User) -> Result<()> {
        // 数据库操作实现
    }
}
```

---

### 5. api-host（API入口）

**职责**：HTTP服务入口，路由定义，中间件

**位置**：`api-host/src/`

**主要文件**：
- `main.rs` - 程序入口
- `app.rs` - 应用组装
- `routes/` - 路由定义
- `middleware/` - 中间件实现

**关键点**：
- ✅ 组装所有依赖（Repository、Service等）
- ✅ 定义HTTP路由和处理器
- ✅ 应用中间件（认证、日志等）
- ✅ 处理HTTP请求和响应

**示例代码结构**：
```rust
// api-host/src/routes/user.rs
pub fn routes() -> Router {
    Router::new()
        .route("/api/users", post(create_user))
}

async fn create_user(Json(cmd): Json<CreateUserCommand>) -> Result<Json<ApiResult<Uuid>>> {
    // 调用Service处理业务逻辑
}
```

---

## 模块间依赖关系

### 依赖关系图

```
api-host
  ├── application (使用Service)
  │     ├── shared (使用类型、错误处理)
  │     └── domain (使用领域模型)
  ├── infrastructure (使用Repository实现、工具)
  │     ├── shared (使用类型、错误处理)
  │     └── domain (使用领域模型)
  └── shared (使用类型、错误处理)

domain
  └── shared (使用类型、错误处理)

application
  ├── shared (使用类型、错误处理)
  └── domain (使用领域模型)

infrastructure
  ├── shared (使用类型、错误处理)
  └── domain (使用领域模型)
```

### 依赖规则

1. **shared** 不依赖业务模块（只依赖标准库和基础工具库）
2. **domain** 只能依赖 `shared`（不能依赖其他业务模块）
3. **application** 可以依赖 `shared`、`domain`（不能依赖infrastructure）
4. **infrastructure** 可以依赖 `shared`、`domain`（不能依赖application）
5. **api-host** 可以依赖所有模块（负责组装）

### 为什么这样设计？

- **避免循环依赖**：application和infrastructure不互相依赖
- **依赖倒置**：application定义接口，infrastructure实现接口
- **清晰边界**：每层职责明确，易于维护

---

## 开发新业务功能完整流程

假设我们要实现一个"商品（Product）"业务功能。

### 步骤1：定义领域模型（domain层）

**文件位置**：`domain/src/product.rs`

**操作步骤**：

1. 创建文件 `domain/src/product.rs`
2. 定义Product实体和相关的值对象、枚举

**代码示例**：

```rust
// domain/src/product.rs
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use shared::{Result, AppError};

/// 商品状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProductStatus {
    Draft,      // 草稿
    Published,  // 已发布
    Archived,   // 已归档
}

/// 商品实体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub price: f64,
    pub stock: u32,
    pub status: ProductStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Product {
    /// 创建新商品
    pub fn new(name: String, description: String, price: f64, stock: u32) -> Result<Self> {
        // 领域规则验证
        if name.is_empty() {
            return Err(AppError::Business("商品名称不能为空".to_string()));
        }
        if price <= 0.0 {
            return Err(AppError::Business("商品价格必须大于0".to_string()));
        }
        
        Ok(Self {
            id: Uuid::new_v4(),
            name,
            description,
            price,
            stock,
            status: ProductStatus::Draft,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        })
    }
    
    /// 更新库存（领域方法）
    pub fn update_stock(mut self, quantity: u32) -> Result<Self> {
        if self.status != ProductStatus::Published {
            return Err(AppError::Business("只能更新已发布商品的库存".to_string()));
        }
        self.stock = quantity;
        self.updated_at = chrono::Utc::now();
        Ok(self)
    }
    
    /// 发布商品
    pub fn publish(mut self) -> Result<Self> {
        if self.status != ProductStatus::Draft {
            return Err(AppError::Business("只能发布草稿状态的商品".to_string()));
        }
        self.status = ProductStatus::Published;
        self.updated_at = chrono::Utc::now();
        Ok(self)
    }
}
```

**关键注意事项**：

- ✅ 使用 `Result<Self>` 返回类型，便于错误处理
- ✅ 领域规则验证放在实体方法内部
- ✅ 使用 `mut self` 或返回新实例来修改状态
- ✅ 时间戳字段使用 `chrono::DateTime<chrono::Utc>`

3. 在 `domain/src/lib.rs` 中导出新模块

```rust
// domain/src/lib.rs
pub mod user;
pub mod order;
pub mod events;
pub mod product;  // 新增

pub use product::{Product, ProductStatus};  // 新增
```

---

### 步骤2：定义Repository接口（application层）

**文件位置**：`application/src/repository.rs`

**操作步骤**：

1. 在 `application/src/repository.rs` 中添加ProductRepository trait

**代码示例**：

```rust
// application/src/repository.rs
use async_trait::async_trait;
use shared::Result;
use domain::{User, Order, Product};  // 添加Product
use uuid::Uuid;

// ... 已有的UserRepository和OrderRepository ...

/// 商品Repository trait
#[async_trait]
pub trait ProductRepository: Send + Sync {
    async fn save(&self, product: Product) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Product>>;
    async fn find_all(&self, page: u32, page_size: u32) -> Result<Vec<Product>>;
    async fn delete(&self, id: Uuid) -> Result<()>;
}
```

2. 在 `application/src/lib.rs` 中导出

```rust
// application/src/lib.rs
pub use repository::{UserRepository, OrderRepository, ProductRepository};  // 添加ProductRepository
```

**关键注意事项**：

- ✅ trait方法必须是 `async fn`
- ✅ trait必须标记 `Send + Sync`（多线程安全）
- ✅ 使用 `#[async_trait]` 宏
- ✅ 返回类型使用 `Result<T>` 或 `Result<Option<T>>`

---

### 步骤3：实现Repository（infrastructure层）

**文件位置**：`infrastructure/src/repository_impl.rs`

**操作步骤**：

1. 在 `infrastructure/src/repository_impl.rs` 中添加实现

**代码示例**：

```rust
// infrastructure/src/repository_impl.rs
use async_trait::async_trait;
use std::sync::Arc;
use shared::{Result, UserId, OrderId, UserRepository, OrderRepository, ProductRepository};  // 添加ProductRepository
use domain::{User, Order, Product};  // 添加Product
use crate::database::DatabasePool;
use uuid::Uuid;

// ... 已有的SqlxUserRepository和SqlxOrderRepository ...

/// 基于sqlx的商品Repository实现
pub struct SqlxProductRepository {
    pool: Arc<DatabasePool>,
}

impl SqlxProductRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ProductRepository for SqlxProductRepository {
    async fn save(&self, product: Product) -> Result<()> {
        let pool = self.pool.get_write_pool();
        
        sqlx::query!(
            r#"
            INSERT INTO products (id, name, description, price, stock, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (id) DO UPDATE SET
                name = $2,
                description = $3,
                price = $4,
                stock = $5,
                status = $6,
                updated_at = $8
            "#,
            product.id,
            product.name,
            product.description,
            product.price,
            product.stock as i32,
            format!("{:?}", product.status),
            product.created_at,
            product.updated_at
        )
        .execute(pool)
        .await
        .map_err(|e| shared::AppError::Database(e))?;
        
        Ok(())
    }
    
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>> {
        let pool = self.pool.get_read_pool();
        
        let row = sqlx::query!(
            "SELECT id, name, description, price, stock, status, created_at, updated_at FROM products WHERE id = $1",
            id
        )
        .fetch_optional(pool)
        .await
        .map_err(|e| shared::AppError::Database(e))?;
        
        if let Some(row) = row {
            // 解析status字符串为枚举
            let status = match row.status.as_str() {
                "Draft" => domain::ProductStatus::Draft,
                "Published" => domain::ProductStatus::Published,
                "Archived" => domain::ProductStatus::Archived,
                _ => return Err(shared::AppError::Internal(anyhow::anyhow!("无效的商品状态"))),
            };
            
            Ok(Some(Product {
                id: row.id,
                name: row.name,
                description: row.description,
                price: row.price,
                stock: row.stock as u32,
                status,
                created_at: row.created_at,
                updated_at: row.updated_at,
            }))
        } else {
            Ok(None)
        }
    }
    
    async fn find_by_name(&self, name: &str) -> Result<Option<Product>> {
        // 类似find_by_id的实现
        // ...
        Ok(None)
    }
    
    async fn find_all(&self, page: u32, page_size: u32) -> Result<Vec<Product>> {
        // 实现分页查询
        // ...
        Ok(vec![])
    }
    
    async fn delete(&self, id: Uuid) -> Result<()> {
        let pool = self.pool.get_write_pool();
        
        sqlx::query!("DELETE FROM products WHERE id = $1", id)
            .execute(pool)
            .await
            .map_err(|e| shared::AppError::Database(e))?;
        
        Ok(())
    }
}
```

2. 在 `infrastructure/src/lib.rs` 中导出

```rust
// infrastructure/src/lib.rs
pub use repository_impl::{SqlxUserRepository, SqlxOrderRepository, SqlxProductRepository};  // 添加
```

**关键注意事项**：

- ✅ 使用 `#[async_trait]` 实现trait
- ✅ 使用 `get_read_pool()` 进行读操作，`get_write_pool()` 进行写操作
- ✅ 错误转换：`sqlx::Error` → `shared::AppError::Database`
- ✅ 使用参数化查询防止SQL注入

---

### 步骤4：实现Service（application层）

**文件位置**：`application/src/product_service.rs`

**操作步骤**：

1. 创建文件 `application/src/product_service.rs`

**代码示例**：

```rust
// application/src/product_service.rs
use std::sync::Arc;
use shared::{Result, ProductRepository};
use domain::{Product, ProductStatus};
use uuid::Uuid;

/// 创建商品命令
#[derive(Debug)]
pub struct CreateProductCommand {
    pub name: String,
    pub description: String,
    pub price: f64,
    pub stock: u32,
}

/// 更新商品库存命令
#[derive(Debug)]
pub struct UpdateStockCommand {
    pub product_id: Uuid,
    pub quantity: u32,
}

/// 商品服务
pub struct ProductService {
    product_repo: Arc<dyn ProductRepository>,
}

impl ProductService {
    pub fn new(product_repo: Arc<dyn ProductRepository>) -> Self {
        Self { product_repo }
    }
    
    /// 创建商品
    pub async fn create_product(&self, cmd: CreateProductCommand) -> Result<Uuid> {
        // 1. 使用领域模型创建商品（包含业务规则验证）
        let product = Product::new(
            cmd.name,
            cmd.description,
            cmd.price,
            cmd.stock,
        )?;
        
        let product_id = product.id;
        
        // 2. 保存到数据库
        self.product_repo.save(product).await?;
        
        // 3. 可以在这里发布领域事件（可选）
        // self.event_bus.publish(ProductCreatedEvent { ... }).await?;
        
        Ok(product_id)
    }
    
    /// 根据ID获取商品
    pub async fn get_product_by_id(&self, id: Uuid) -> Result<Option<Product>> {
        self.product_repo.find_by_id(id).await
    }
    
    /// 更新商品库存
    pub async fn update_stock(&self, cmd: UpdateStockCommand) -> Result<()> {
        // 1. 获取商品
        let product = self.product_repo
            .find_by_id(cmd.product_id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("商品 {} 不存在", cmd.product_id)))?;
        
        // 2. 使用领域方法更新库存（包含业务规则验证）
        let updated_product = product.update_stock(cmd.quantity)?;
        
        // 3. 保存更新
        self.product_repo.save(updated_product).await?;
        
        Ok(())
    }
    
    /// 发布商品
    pub async fn publish_product(&self, id: Uuid) -> Result<()> {
        let product = self.product_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("商品 {} 不存在", id)))?;
        
        let published_product = product.publish()?;
        self.product_repo.save(published_product).await?;
        
        Ok(())
    }
    
    /// 获取商品列表（分页）
    pub async fn list_products(&self, page: u32, page_size: u32) -> Result<Vec<Product>> {
        self.product_repo.find_all(page, page_size).await
    }
}
```

2. 在 `application/src/lib.rs` 中导出

```rust
// application/src/lib.rs
pub mod user_service;
pub mod order_service;
pub mod repository;
pub mod product_service;  // 新增

pub use product_service::{ProductService, CreateProductCommand, UpdateStockCommand};  // 新增
```

**关键注意事项**：

- ✅ Service不包含业务规则，规则在domain层
- ✅ Service负责流程编排：获取数据 → 调用领域方法 → 保存数据
- ✅ 通过构造函数注入依赖（Repository）
- ✅ 所有方法都是 `async fn`
- ✅ 错误处理使用 `?` 操作符传播

---

### 步骤5：定义路由和处理器（api-host层）

**文件位置**：`api-host/src/routes/product.rs`

**操作步骤**：

1. 创建文件 `api-host/src/routes/product.rs`

#### HTTP 请求方式说明

在 Axum 中，使用 `routing` 模块提供的函数来定义 HTTP 请求方式：

| HTTP 方法 | Axum 函数 | 用途 | 示例 |
|-----------|----------|------|------|
| GET | `get` | 获取资源 | 查询用户信息、获取列表 |
| POST | `post` | 创建资源 | 创建用户、创建订单 |
| PUT | `put` | 完整更新资源 | 更新整个商品信息 |
| PATCH | `patch` | 部分更新资源 | 更新商品库存 |
| DELETE | `delete` | 删除资源 | 删除用户、删除订单 |

**路由注册语法：**

```rust
Router::new()
    .route("/api/products", post(create_product))      // POST 请求
    .route("/api/products/{id}", get(get_product))    // GET 请求
    .route("/api/products/{id}", put(update_product)) // PUT 请求
    .route("/api/products/{id}", delete(delete_product)) // DELETE 请求
```

**路径参数语法：**

- 使用 `{id}` 定义路径参数（Axum 0.8+）
- 旧版本使用 `:id`（已废弃）

#### OpenAPI/Swagger 文档注解

为了在 Swagger UI 中显示 API 文档，需要使用 `#[utoipa::path]` 注解：

**基本语法：**

```rust
#[utoipa::path(
    get,                    // HTTP 方法
    path = "/api/products/{id}",  // 路由路径
    tag = "products",       // 分组标签
    params(                 // 路径参数
        ("id" = String, Path, description = "商品ID"),
    ),
    responses(              // 响应定义
        (status = 200, description = "获取成功"),
        (status = 404, description = "商品不存在"),
    ),
)]
```

**完整代码示例：**

```rust
// api-host/src/routes/product.rs
use axum::{
    Router,
    routing::{get, post, put, delete},
    Json,
    extract::{Path, State},
};
use shared::{ApiResult, Result};
use application::{ProductService, CreateProductCommand, UpdateStockCommand};
use uuid::Uuid;
use std::sync::Arc;

/// 创建商品
/// 
/// 创建一个新商品
#[utoipa::path(
    post,
    path = "/api/products",
    tag = "products",
    request_body(
        content_type = "application/json",
        description = "商品创建信息，包含 name, description, price, stock"
    ),
    responses(
        (status = 200, description = "商品创建成功"),
    ),
)]
pub async fn create_product(
    State(service): State<Arc<ProductService>>,
    Json(cmd): Json<CreateProductCommand>,
) -> Result<Json<ApiResult<Uuid>>> {
    let product_id = service.create_product(cmd).await?;
    Ok(Json(ApiResult::success(product_id)))
}

/// 获取商品信息
/// 
/// 根据商品ID获取商品详细信息
#[utoipa::path(
    get,
    path = "/api/products/{id}",
    tag = "products",
    params(
        ("id" = String, Path, description = "商品ID"),
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 404, description = "商品不存在"),
    ),
)]
pub async fn get_product(
    State(service): State<Arc<ProductService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResult<serde_json::Value>>> {
    let product = service
        .get_product_by_id(id)
        .await?
        .ok_or_else(|| shared::AppError::NotFound(format!("商品 {} 不存在", id)))?;
    
    Ok(Json(ApiResult::success(serde_json::json!({
        "id": product.id,
        "name": product.name,
        "description": product.description,
        "price": product.price,
        "stock": product.stock,
        "status": format!("{:?}", product.status),
    }))))
}

/// 更新商品库存
/// 
/// 更新指定商品的库存数量
#[utoipa::path(
    put,
    path = "/api/products/{id}/stock",
    tag = "products",
    params(
        ("id" = String, Path, description = "商品ID"),
    ),
    request_body(
        content_type = "application/json",
        description = "库存更新信息，包含 quantity"
    ),
    responses(
        (status = 200, description = "更新成功"),
        (status = 404, description = "商品不存在"),
    ),
)]
pub async fn update_stock(
    State(service): State<Arc<ProductService>>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<UpdateStockCommand>,
) -> Result<Json<ApiResult<()>>> {
    service.update_stock(cmd).await?;
    Ok(Json(ApiResult::success(())))
}

/// 删除商品
/// 
/// 删除指定商品
#[utoipa::path(
    delete,
    path = "/api/products/{id}",
    tag = "products",
    params(
        ("id" = String, Path, description = "商品ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "商品不存在"),
    ),
)]
pub async fn delete_product(
    State(service): State<Arc<ProductService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResult<()>>> {
    service.delete_product(id).await?;
    Ok(Json(ApiResult::success(())))
}

/// 获取商品列表
/// 
/// 分页获取商品列表
#[utoipa::path(
    get,
    path = "/api/products",
    tag = "products",
    params(
        ("page" = u32, Query, description = "页码，从1开始"),
        ("page_size" = u32, Query, description = "每页数量"),
    ),
    responses(
        (status = 200, description = "获取成功"),
    ),
)]
pub async fn list_products(
    State(service): State<Arc<ProductService>>,
    // 注意：查询参数需要使用 Query 提取器
) -> Result<Json<ApiResult<Vec<serde_json::Value>>>> {
    let products = service.list_products(1, 10).await?;
    
    let result: Vec<serde_json::Value> = products
        .into_iter()
        .map(|p| serde_json::json!({
            "id": p.id,
            "name": p.name,
            "price": p.price,
            "stock": p.stock,
        }))
        .collect();
    
    Ok(Json(ApiResult::success(result)))
}

/// 注册商品路由
pub fn routes() -> Router {
    Router::new()
        .route("/api/products", post(create_product))
        .route("/api/products", get(list_products))  // 注意：同一路径不同方法
        .route("/api/products/{id}", get(get_product))
        .route("/api/products/{id}/stock", put(update_stock))
        .route("/api/products/{id}", delete(delete_product))
}
```

**关键注意事项：**

- ✅ 每个路由处理函数都需要 `#[utoipa::path]` 注解才能在 Swagger 中显示
- ✅ `path` 必须与实际路由路径完全匹配
- ✅ `tag` 用于在 Swagger UI 中分组显示
- ✅ `params` 定义路径参数（`{id}`）或查询参数（`?page=1`）
- ✅ `request_body` 用于 POST/PUT 请求的请求体说明
- ✅ `responses` 定义可能的响应状态码和描述

2. 在 `api-host/src/routes/mod.rs` 中注册

```rust
// api-host/src/routes/mod.rs
pub mod health;
pub mod user;
pub mod order;
pub mod product;  // 新增
```

3. 在 `api-host/src/openapi.rs` 中注册路径（用于 Swagger 文档）

```rust
// api-host/src/openapi.rs
use utoipa::OpenApi;
use crate::routes::health::HealthStatus;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::routes::health::health_check,
        crate::routes::user::create_user,
        crate::routes::user::get_user,
        crate::routes::order::create_order,
        crate::routes::order::get_order,
        // 新增：商品相关路径
        crate::routes::product::create_product,
        crate::routes::product::get_product,
        crate::routes::product::update_stock,
        crate::routes::product::delete_product,
        crate::routes::product::list_products,
    ),
    components(schemas(
        HealthStatus,
        // 可以在这里添加其他需要显示的 Schema
    )),
    tags(
        (name = "health", description = "健康检查相关接口"),
        (name = "users", description = "用户管理相关接口"),
        (name = "orders", description = "订单管理相关接口"),
        (name = "products", description = "商品管理相关接口"),  // 新增
    ),
)]
pub struct ApiDoc;

impl ApiDoc {
    pub fn openapi() -> utoipa::openapi::OpenApi {
        <ApiDoc as utoipa::OpenApi>::openapi()
    }
}
```

4. 在 `api-host/src/app.rs` 中合并路由

```rust
// api-host/src/app.rs
pub async fn create_app(swagger_config: &SwaggerConfig) -> Result<Router> {
    let mut app = Router::new();
    
    // 根据配置决定是否添加 Swagger UI
    if swagger_config.enabled {
        app = app.merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", ApiDoc::openapi())
        );
    }
    
    app = app
        .merge(routes::health::routes())
        .merge(routes::user::routes())
        .merge(routes::order::routes())
        .merge(routes::product::routes())  // 新增
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn(middleware::auth::auth_middleware));
    
    Ok(app)
}
```

#### Swagger UI 访问

配置完成后，可以通过以下方式访问 Swagger 文档：

1. **Swagger UI 界面**：`http://localhost:3000/swagger-ui`
2. **OpenAPI JSON**：`http://localhost:3000/api-docs/openapi.json`

**配置 Swagger：**

在 `api-host/config/app.toml` 中配置：

```toml
[swagger]
enabled = true      # 是否启用 Swagger UI
auto_open = true    # 开发环境自动打开浏览器
```

**生产环境建议：**

```toml
[swagger]
enabled = false     # 生产环境禁用 Swagger
auto_open = false
```

**关键注意事项**：

- ✅ 使用 `State` 提取器注入Service
- ✅ 使用 `Json` 提取器处理JSON请求体
- ✅ 使用 `Path` 提取器获取路径参数
- ✅ 返回统一的 `ApiResult<T>` 格式
- ✅ 错误自动转换为HTTP状态码

---

### 步骤6：组装依赖（api-host层）

**文件位置**：`api-host/src/app.rs`

**操作步骤**：

修改 `create_app` 函数，组装所有依赖

**代码示例**：

```rust
// api-host/src/app.rs
use std::sync::Arc;
use infrastructure::{
    get_database_pool,
    Argon2PasswordService,
    SqlxUserRepository,
    SqlxOrderRepository,
    SqlxProductRepository,  // 新增
};
use application::{
    UserService,
    OrderService,
    ProductService,  // 新增
};

pub async fn create_app() -> Result<Router> {
    // 1. 获取数据库连接池
    let db_pool = get_database_pool();
    
    // 2. 创建Repository实例
    let user_repo = Arc::new(SqlxUserRepository::new(db_pool.clone()));
    let order_repo = Arc::new(SqlxOrderRepository::new(db_pool.clone()));
    let product_repo = Arc::new(SqlxProductRepository::new(db_pool.clone()));  // 新增
    
    // 3. 创建工具服务
    let password_service = Arc::new(Argon2PasswordService::new());
    
    // 4. 创建Service实例
    let user_service = Arc::new(UserService::new(
        user_repo.clone(),
        password_service.clone(),
    ));
    let order_service = Arc::new(OrderService::new(
        order_repo.clone(),
        user_repo.clone(),
    ));
    let product_service = Arc::new(ProductService::new(product_repo));  // 新增
    
    // 5. 创建路由并注入State
    let app = Router::new()
        .merge(routes::health::routes())
        .merge(routes::user::routes())
        .merge(routes::order::routes())
        .merge(routes::product::routes())  // 新增
        .layer(axum::Extension(user_service))  // 注入State（旧方式）
        .layer(axum::Extension(order_service))
        .layer(axum::Extension(product_service))  // 新增
        // 或者使用新的State方式（推荐）
        .with_state(AppState {
            user_service,
            order_service,
            product_service,
        });
    
    Ok(app)
}

// 定义应用状态（如果使用State方式）
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService>,
    pub order_service: Arc<OrderService>,
    pub product_service: Arc<ProductService>,
}
```

**关键注意事项**：

- ✅ 使用 `Arc` 共享所有权（多线程安全）
- ✅ 按顺序创建：Repository → Service → Router
- ✅ 使用 `clone()` 共享连接池和Repository
- ✅ 通过 `State` 或 `Extension` 注入到路由

---

### 步骤7：创建数据库表结构（可选）

**文件位置**：`migrations/YYYYMMDDHHMMSS_create_products_table.sql`

**操作步骤**：

1. 创建迁移文件

```sql
-- migrations/20250101000002_create_products_table.sql
CREATE TABLE products (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    description TEXT,
    price DECIMAL(10, 2) NOT NULL,
    stock INTEGER NOT NULL DEFAULT 0,
    status VARCHAR(50) NOT NULL DEFAULT 'Draft',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_products_name ON products(name);
CREATE INDEX idx_products_status ON products(status);
```

2. 运行迁移

```bash
DATABASE_URL=postgresql://postgres:postgres@localhost:5432/rust_api sqlx migrate run
```

---

## 开发工具类

### 场景：开发一个"文件上传工具类"

### 步骤1：在infrastructure层创建工具模块

**文件位置**：`infrastructure/src/file_upload.rs`

**代码示例**：

```rust
// infrastructure/src/file_upload.rs
use anyhow::Result;
use std::path::Path;
use tokio::fs;

/// 文件上传服务
pub struct FileUploadService {
    upload_dir: String,
    max_file_size: u64,
}

impl FileUploadService {
    pub fn new(upload_dir: String, max_file_size: u64) -> Self {
        Self {
            upload_dir,
            max_file_size,
        }
    }
    
    /// 保存文件
    pub async fn save_file(&self, filename: &str, content: &[u8]) -> Result<String> {
        // 1. 验证文件大小
        if content.len() as u64 > self.max_file_size {
            return Err(anyhow::anyhow!("文件大小超过限制"));
        }
        
        // 2. 生成唯一文件名
        let unique_filename = format!("{}_{}", uuid::Uuid::new_v4(), filename);
        let file_path = Path::new(&self.upload_dir).join(&unique_filename);
        
        // 3. 确保目录存在
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).await?;
        }
        
        // 4. 写入文件
        fs::write(&file_path, content).await?;
        
        Ok(unique_filename)
    }
    
    /// 删除文件
    pub async fn delete_file(&self, filename: &str) -> Result<()> {
        let file_path = Path::new(&self.upload_dir).join(filename);
        fs::remove_file(file_path).await?;
        Ok(())
    }
}
```

### 步骤2：在infrastructure/src/lib.rs中导出

```rust
// infrastructure/src/lib.rs
pub mod file_upload;  // 新增

pub use file_upload::FileUploadService;  // 新增
```

### 步骤3：在配置中添加文件上传配置

```rust
// infrastructure/src/config.rs
#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    // ... 已有配置
    pub file_upload: FileUploadConfig,  // 新增
}

#[derive(Debug, Deserialize, Clone)]
pub struct FileUploadConfig {
    pub upload_dir: String,
    pub max_file_size: u64,
}
```

### 步骤4：在api-host中使用

```rust
// api-host/src/routes/upload.rs
use infrastructure::FileUploadService;

async fn upload_file(
    State(service): State<Arc<FileUploadService>>,
    // ... 文件上传处理
) -> Result<Json<ApiResult<String>>> {
    // 使用FileUploadService
}
```

**关键注意事项**：

- ✅ 工具类放在 `infrastructure` 层
- ✅ 不包含业务逻辑，只提供技术能力
- ✅ 使用 `anyhow::Result` 处理内部错误
- ✅ 异步方法使用 `async fn`

---

## 开发中间件

### 场景：开发一个"请求日志中间件"

### 步骤1：在api-host层创建中间件

**文件位置**：`api-host/src/middleware/logging.rs`

**代码示例**：

```rust
// api-host/src/middleware/logging.rs
use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};
use tracing::{info, error};
use std::time::Instant;

/// 请求日志中间件
pub async fn request_logging_middleware(
    request: Request,
    next: Next,
) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let start_time = Instant::now();
    
    info!("请求开始: {} {}", method, uri);
    
    let response = next.run(request).await;
    
    let duration = start_time.elapsed();
    let status = response.status();
    
    if status.is_success() {
        info!("请求完成: {} {} - 状态: {} - 耗时: {:?}", method, uri, status, duration);
    } else {
        error!("请求失败: {} {} - 状态: {} - 耗时: {:?}", method, uri, status, duration);
    }
    
    response
}
```

### 步骤2：在api-host/src/middleware/mod.rs中导出

```rust
// api-host/src/middleware/mod.rs
pub mod auth;
pub mod logging;  // 新增
```

### 步骤3：在app.rs中应用中间件

```rust
// api-host/src/app.rs
pub async fn create_app() -> Result<Router> {
    let app = Router::new()
        .merge(routes::health::routes())
        // ...
        .layer(axum::middleware::from_fn(middleware::auth::auth_middleware))
        .layer(axum::middleware::from_fn(middleware::logging::request_logging_middleware));  // 新增
    
    Ok(app)
}
```

**关键注意事项**：

- ✅ 中间件放在 `api-host/src/middleware/` 目录
- ✅ 中间件函数签名：`async fn(Request, Next) -> Response`
- ✅ 使用 `tracing` 记录日志
- ✅ 使用 `layer` 方法应用中间件
- ✅ 中间件顺序很重要（从上到下执行）

---

## 路由开发详解

### HTTP 请求方式

在 Axum 中，使用 `axum::routing` 模块提供的函数来定义不同的 HTTP 方法：

| HTTP 方法 | Axum 函数 | 典型用途 | 示例路由 |
|-----------|----------|---------|---------|
| GET | `get` | 查询资源 | `/api/users/{id}` |
| POST | `post` | 创建资源 | `/api/users` |
| PUT | `put` | 完整更新资源 | `/api/users/{id}` |
| PATCH | `patch` | 部分更新资源 | `/api/users/{id}/status` |
| DELETE | `delete` | 删除资源 | `/api/users/{id}` |

**路由注册示例：**

```rust
use axum::{Router, routing::{get, post, put, delete}};

pub fn routes() -> Router {
    Router::new()
        .route("/api/users", post(create_user))        // POST 创建
        .route("/api/users", get(list_users))          // GET 列表
        .route("/api/users/{id}", get(get_user))       // GET 单个
        .route("/api/users/{id}", put(update_user))     // PUT 更新
        .route("/api/users/{id}", delete(delete_user)) // DELETE 删除
}
```

### 路径参数提取

**单个路径参数：**

```rust
use axum::extract::Path;
use uuid::Uuid;

pub async fn get_user(Path(id): Path<Uuid>) -> Json<ApiResult<User>> {
    // id 是 Uuid 类型
}
```

**多个路径参数：**

```rust
pub async fn get_order_items(
    Path((order_id, item_id)): Path<(Uuid, Uuid)>
) -> Json<ApiResult<OrderItem>> {
    // order_id 和 item_id 都是 Uuid 类型
}
```

**路径参数类型：**

- `String` - 字符串参数
- `Uuid` - UUID 参数（需要实现 FromStr）
- `i32`, `i64`, `u32`, `u64` - 数字参数
- 自定义类型（需要实现 `FromStr`）

### 查询参数提取

```rust
use axum::extract::Query;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct PaginationParams {
    page: Option<u32>,
    page_size: Option<u32>,
}

pub async fn list_users(
    Query(params): Query<PaginationParams>
) -> Json<ApiResult<Vec<User>>> {
    let page = params.page.unwrap_or(1);
    let page_size = params.page_size.unwrap_or(10);
    // ...
}
```

### 请求体提取

```rust
use axum::Json;

pub async fn create_user(
    Json(cmd): Json<CreateUserCommand>
) -> Json<ApiResult<Uuid>> {
    // cmd 是 CreateUserCommand 类型
}
```

---

## Swagger/OpenAPI 文档

### 概述

项目使用 `utoipa` 和 `utoipa-swagger-ui` 来生成和展示 OpenAPI/Swagger 文档。

### 配置 Swagger

在 `api-host/config/app.toml` 中配置：

```toml
[swagger]
enabled = true      # 是否启用 Swagger UI
auto_open = true    # 开发环境自动打开浏览器
```

### 为路由添加 OpenAPI 注解

每个路由处理函数都需要 `#[utoipa::path]` 注解才能在 Swagger 中显示：

**基本结构：**

```rust
#[utoipa::path(
    get,                              // HTTP 方法
    path = "/api/users/{id}",         // 路由路径（必须与实际路径匹配）
    tag = "users",                    // 分组标签
    params(                           // 路径参数或查询参数
        ("id" = String, Path, description = "用户ID"),
    ),
    request_body(                     // 请求体（POST/PUT 需要）
        content_type = "application/json",
        description = "用户创建信息"
    ),
    responses(                        // 响应定义
        (status = 200, description = "获取成功"),
        (status = 404, description = "用户不存在"),
    ),
)]
pub async fn get_user(Path(id): Path<Uuid>) -> Json<ApiResult<User>> {
    // 实现
}
```

### 常见注解模式

**1. GET 请求（带路径参数）：**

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
        (status = 404, description = "用户不存在"),
    ),
)]
```

**2. POST 请求（带请求体）：**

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
        (status = 200, description = "用户创建成功"),
    ),
)]
```

**3. PUT 请求（路径参数 + 请求体）：**

```rust
#[utoipa::path(
    put,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = String, Path, description = "用户ID"),
    ),
    request_body(
        content_type = "application/json",
        description = "用户更新信息"
    ),
    responses(
        (status = 200, description = "更新成功"),
        (status = 404, description = "用户不存在"),
    ),
)]
```

**4. DELETE 请求：**

```rust
#[utoipa::path(
    delete,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = String, Path, description = "用户ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "用户不存在"),
    ),
)]
```

**5. GET 请求（带查询参数）：**

```rust
#[utoipa::path(
    get,
    path = "/api/users",
    tag = "users",
    params(
        ("page" = u32, Query, description = "页码，从1开始"),
        ("page_size" = u32, Query, description = "每页数量"),
    ),
    responses(
        (status = 200, description = "获取成功"),
    ),
)]
```

### 注册路径到 OpenAPI

在 `api-host/src/openapi.rs` 中注册所有路径：

```rust
#[derive(OpenApi)]
#[openapi(
    paths(
        // 健康检查
        crate::routes::health::health_check,
        // 用户相关
        crate::routes::user::create_user,
        crate::routes::user::get_user,
        // 订单相关
        crate::routes::order::create_order,
        crate::routes::order::get_order,
        // 商品相关（示例）
        crate::routes::product::create_product,
        crate::routes::product::get_product,
    ),
    components(schemas(
        HealthStatus,
        // 可以添加需要显示的 Schema
    )),
    tags(
        (name = "health", description = "健康检查相关接口"),
        (name = "users", description = "用户管理相关接口"),
        (name = "orders", description = "订单管理相关接口"),
        (name = "products", description = "商品管理相关接口"),
    ),
)]
pub struct ApiDoc;
```

### 访问 Swagger UI

配置完成后，访问：

- **Swagger UI**：`http://localhost:3000/swagger-ui`
- **OpenAPI JSON**：`http://localhost:3000/api-docs/openapi.json`

### 简化注解（使用宏）

项目提供了宏来简化常用注解的编写，详见 `api-host/src/macros.rs`。

**宏的位置**：`api-host/src/macros.rs`

**可用的宏**：
- `api_get!` - 简化 GET 请求的 OpenAPI 注解
- `api_post!` - 简化 POST 请求的 OpenAPI 注解
- `api_put!` - 简化 PUT 请求的 OpenAPI 注解
- `api_delete!` - 简化 DELETE 请求的 OpenAPI 注解

#### 使用宏的步骤

1. **导入宏**（在路由文件中）：

```rust
use crate::{api_get, api_post, api_put, api_delete};
```

2. **使用宏替代 `#[utoipa::path]` 注解**

#### 宏使用示例

**示例1：GET 请求（带路径参数）**

```rust
use crate::api_get;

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
```

**示例2：GET 请求（不带路径参数）**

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

**示例3：POST 请求**

```rust
use crate::api_post;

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

**示例4：PUT 请求（带路径参数和请求体）**

```rust
use crate::api_put;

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
```

**示例5：DELETE 请求**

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

#### 宏 vs 完整注解对比

**使用宏（推荐）**：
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

**使用完整注解**：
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
    ),
)]
pub async fn create_user(Json(cmd): Json<CreateUserCommand>) -> Json<ApiResult<Uuid>> {
    // 实现
}
```

**优势**：
- ✅ 代码更简洁
- ✅ 减少重复代码
- ✅ 统一响应格式
- ✅ 易于维护

#### 查看宏定义和示例

要了解宏的完整定义和所有可用选项，请查看：

1. **宏定义文件**：`api-host/src/macros.rs`
   - 包含所有宏的完整定义
   - 每个宏都有详细的文档注释和示例
   - 可以直接在 IDE 中查看

2. **使用示例文档**：`api-host/src/routes/MACROS_EXAMPLES(路由宏使用示例).md`
   - 包含所有宏的完整使用示例
   - 展示了 GET、POST、PUT、DELETE 等各种场景
   - 对比了使用宏和完整注解的区别
   - 提供了完整的代码示例

**查看示例文档的方法**：

```bash
# 方法1：直接查看文件
cat api-host/src/routes/MACROS_EXAMPLES(路由宏使用示例).md

# 方法2：在 IDE 中打开
# api-host/src/routes/MACROS_EXAMPLES(路由宏使用示例).md
```

**快速参考**：

- **宏定义**：`api-host/src/macros.rs`
- **使用示例**：`api-host/src/routes/MACROS_EXAMPLES(路由宏使用示例).md`
- **开发指南**：本文档的"简化注解（使用宏）"章节

### 生产环境建议

生产环境建议禁用 Swagger：

```toml
[swagger]
enabled = false
auto_open = false
```

---

## 关键注意事项

### 1. 错误处理

**规则**：
- ✅ 使用 `shared::Result<T>` 作为返回类型
- ✅ 使用 `?` 操作符传播错误
- ✅ 在domain层使用 `AppError::Business` 表示业务错误
- ✅ 在infrastructure层将技术错误转换为 `AppError`

**示例**：

```rust
// ✅ 正确
pub fn create_order(items: Vec<OrderItem>) -> Result<Order> {
    if items.is_empty() {
        return Err(AppError::Business("订单项不能为空".to_string()));
    }
    // ...
}

// ❌ 错误：不要panic
pub fn create_order(items: Vec<OrderItem>) -> Order {
    if items.is_empty() {
        panic!("订单项不能为空");  // 不要这样做！
    }
}
```

### 2. 异步编程

**规则**：
- ✅ 所有I/O操作必须是异步的
- ✅ 使用 `tokio::time::sleep` 而不是 `std::thread::sleep`
- ✅ 使用 `async fn` 定义异步函数
- ✅ 使用 `.await` 等待异步操作完成

**示例**：

```rust
// ✅ 正确
pub async fn get_user(&self, id: UserId) -> Result<Option<User>> {
    self.user_repo.find_by_id(id).await  // 使用.await
}

// ❌ 错误：不要在async函数中使用阻塞操作
pub async fn bad_example() {
    std::thread::sleep(Duration::from_secs(1));  // 阻塞！
}
```

### 3. 所有权和借用

**规则**：
- ✅ 优先使用 `&self`（不可变借用）
- ✅ 需要修改时使用 `mut self` 或返回新实例
- ✅ 使用 `Arc` 共享所有权（多线程场景）
- ✅ 避免不必要的 `clone()`

**示例**：

```rust
// ✅ 正确：返回新实例
pub fn transition_to(mut self, new_status: OrderStatus) -> Result<Self> {
    self.status = new_status;
    Ok(self)
}

// ✅ 正确：使用Arc共享
let service = Arc::new(UserService::new(...));
```

### 4. 类型安全

**规则**：
- ✅ 使用强类型（如 `UserId`、`OrderId`）
- ✅ 避免使用原始类型（如 `String`、`i32`）作为ID
- ✅ 使用枚举表示状态
- ✅ 充分利用Rust的类型系统

**示例**：

```rust
// ✅ 正确：使用类型别名
pub type UserId = Uuid;

// ✅ 正确：使用枚举
pub enum OrderStatus {
    Draft,
    Pending,
    // ...
}
```

### 5. 依赖注入

**规则**：
- ✅ 通过构造函数注入依赖
- ✅ 使用 `Arc<dyn Trait>` 存储trait对象
- ✅ 在api-host层组装所有依赖
- ✅ 避免在模块内部创建依赖

**示例**：

```rust
// ✅ 正确：通过构造函数注入
pub struct UserService {
    user_repo: Arc<dyn UserRepository>,
}

impl UserService {
    pub fn new(user_repo: Arc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }
}

// ❌ 错误：在内部创建依赖
impl UserService {
    pub fn new() -> Self {
        let repo = SqlxUserRepository::new(...);  // 不要这样做！
        Self { user_repo: Arc::new(repo) }
    }
}
```

---

## 配置和生效方法

### 1. 添加新配置项

**步骤**：

1. 在 `infrastructure/src/config.rs` 中添加配置结构

```rust
#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    // ... 已有配置
    pub new_feature: NewFeatureConfig,  // 新增
}

#[derive(Debug, Deserialize, Clone)]
pub struct NewFeatureConfig {
    pub enabled: bool,
    pub timeout: u64,
}
```

2. 在 `api-host/config/app.toml` 中添加配置值

```toml
[new_feature]
enabled = true
timeout = 30
```

3. 在代码中使用配置

```rust
let config = load_config()?;
if config.new_feature.enabled {
    // 使用新功能
}
```

### 2. 添加新的依赖库

**步骤**：

1. 在根目录 `Cargo.toml` 的 `[workspace.dependencies]` 中添加

```toml
[workspace.dependencies]
# ... 已有依赖
new_library = "1.0"  # 新增
```

2. 在子模块的 `Cargo.toml` 中引用

```toml
[dependencies]
new_library.workspace = true
```

### 3. 添加新的路由

**步骤**：

1. 创建路由文件 `api-host/src/routes/new_feature.rs`
2. 在 `api-host/src/routes/mod.rs` 中注册
3. 在 `api-host/src/app.rs` 中合并路由

### 4. 添加新的中间件

**步骤**：

1. 创建中间件文件 `api-host/src/middleware/new_middleware.rs`
2. 在 `api-host/src/middleware/mod.rs` 中导出
3. 在 `api-host/src/app.rs` 中使用 `layer` 应用

---

## 常见问题解答

### Q1: 如何调试代码？

**A**: 
- 使用 `tracing::debug!` 记录调试信息
- 使用 `cargo run` 运行项目
- 使用IDE的调试器（如VS Code的Rust插件）

### Q2: 如何运行测试？

**A**: 
```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test --package shared

# 显示测试输出
cargo test -- --nocapture
```

### Q3: 如何添加新的数据库表？

**A**: 
1. 创建迁移文件 `migrations/YYYYMMDDHHMMSS_create_table_name.sql`
2. 运行 `sqlx migrate run`
3. 在Repository实现中添加对应的数据库操作

### Q4: 如何处理数据库事务？

**A**: 
```rust
let mut txn = pool.begin().await?;
// 执行多个操作
txn.commit().await?;
```

### Q5: 如何实现分页查询？

**A**: 
```rust
pub async fn find_all(&self, page: u32, page_size: u32) -> Result<Vec<Product>> {
    let offset = (page - 1) * page_size;
    sqlx::query!("SELECT * FROM products LIMIT $1 OFFSET $2", page_size, offset)
        .fetch_all(pool)
        .await
}
```

### Q6: 如何实现缓存？

**A**: 
```rust
use infrastructure::get_cache_service;

let cache = get_cache_service();

// 获取缓存
if let Some(value) = cache.get::<Product>("product:123").await? {
    return Ok(value);
}

// 设置缓存
cache.set("product:123", &product, Duration::from_secs(3600)).await?;
```

### Q7: 如何处理文件上传？

**A**: 
1. 使用 `axum::extract::Multipart` 提取文件
2. 使用 `FileUploadService` 保存文件
3. 返回文件路径或URL

### Q8: 如何实现认证？

**A**: 
1. 在 `middleware/auth.rs` 中实现JWT验证
2. 从请求头提取token
3. 验证token有效性
4. 提取用户信息并传递给下一个中间件

---

## 快速参考

### 文件位置速查表

| 功能 | 文件位置 | 说明 |
|------|---------|------|
| 领域模型 | `domain/src/{entity}.rs` | 业务实体和领域规则 |
| Repository接口 | `application/src/repository.rs` | Repository trait定义 |
| Repository实现 | `infrastructure/src/repository_impl.rs` | 数据库操作实现 |
| Service | `application/src/{entity}_service.rs` | 业务流程编排 |
| 路由 | `api-host/src/routes/{entity}.rs` | HTTP路由定义 |
| 中间件 | `api-host/src/middleware/{name}.rs` | 中间件实现 |
| 工具类 | `infrastructure/src/{tool}.rs` | 技术工具实现 |
| 配置 | `infrastructure/src/config.rs` | 配置结构定义 |
| 配置文件 | `api-host/config/app.toml` | 实际配置文件 |

### 代码模板

#### 领域模型模板

```rust
// domain/src/{entity}.rs
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use shared::{Result, AppError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {Entity} {
    pub id: Uuid,
    // ... 字段
}

impl {Entity} {
    pub fn new(/* 参数 */) -> Result<Self> {
        // 业务规则验证
        Ok(Self {
            id: Uuid::new_v4(),
            // ...
        })
    }
}
```

#### Repository接口模板

```rust
// application/src/repository.rs
use async_trait::async_trait;
use shared::Result;
use domain::{Entity};
use uuid::Uuid;

#[async_trait]
pub trait {Entity}Repository: Send + Sync {
    async fn save(&self, entity: {Entity}) -> Result<()>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<{Entity}>>;
}
```

#### Repository实现模板

```rust
// infrastructure/src/repository_impl.rs
pub struct Sqlx{Entity}Repository {
    pool: Arc<DatabasePool>,
}

#[async_trait]
impl {Entity}Repository for Sqlx{Entity}Repository {
    async fn save(&self, entity: {Entity}) -> Result<()> {
        // 数据库操作
        Ok(())
    }
}
```

#### Service模板

```rust
// application/src/{entity}_service.rs
pub struct {Entity}Service {
    {entity}_repo: Arc<dyn {Entity}Repository>,
}

impl {Entity}Service {
    pub fn new({entity}_repo: Arc<dyn {Entity}Repository>) -> Self {
        Self { {entity}_repo }
    }
    
    pub async fn create_{entity}(&self, cmd: Create{Entity}Command) -> Result<Uuid> {
        let entity = {Entity}::new(/* ... */)?;
        self.{entity}_repo.save(entity).await?;
        Ok(entity.id)
    }
}
```

#### 路由模板

**完整的路由模块模板（包含 OpenAPI 注解）：**

```rust
// api-host/src/routes/{entity}.rs
use axum::{
    Router,
    routing::{get, post, put, delete},
    Json,
    extract::{Path, State, Query},
};
use shared::{ApiResult, Result};
use application::{{Entity}Service, Create{Entity}Command, Update{Entity}Command};
use uuid::Uuid;
use std::sync::Arc;
use serde::Deserialize;

// 查询参数结构（可选）
#[derive(Deserialize)]
pub struct ListParams {
    page: Option<u32>,
    page_size: Option<u32>,
}

/// 创建{Entity}
/// 
/// 创建一个新的{Entity}
#[utoipa::path(
    post,
    path = "/api/{entities}",
    tag = "{entities}",
    request_body(
        content_type = "application/json",
        description = "{Entity}创建信息"
    ),
    responses(
        (status = 200, description = "创建成功"),
    ),
)]
pub async fn create_{entity}(
    State(service): State<Arc<{Entity}Service>>,
    Json(cmd): Json<Create{Entity}Command>,
) -> Result<Json<ApiResult<Uuid>>> {
    let id = service.create_{entity}(cmd).await?;
    Ok(Json(ApiResult::success(id)))
}

/// 获取{Entity}信息
/// 
/// 根据ID获取{Entity}详细信息
#[utoipa::path(
    get,
    path = "/api/{entities}/{id}",
    tag = "{entities}",
    params(
        ("id" = String, Path, description = "{Entity}ID"),
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 404, description = "{Entity}不存在"),
    ),
)]
pub async fn get_{entity}(
    State(service): State<Arc<{Entity}Service>>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResult<serde_json::Value>>> {
    let entity = service
        .get_{entity}_by_id(id)
        .await?
        .ok_or_else(|| shared::AppError::NotFound(format!("{Entity} {} 不存在", id)))?;
    
    Ok(Json(ApiResult::success(serde_json::json!({
        "id": entity.id,
        // 其他字段...
    }))))
}

/// 更新{Entity}
/// 
/// 更新{Entity}信息
#[utoipa::path(
    put,
    path = "/api/{entities}/{id}",
    tag = "{entities}",
    params(
        ("id" = String, Path, description = "{Entity}ID"),
    ),
    request_body(
        content_type = "application/json",
        description = "{Entity}更新信息"
    ),
    responses(
        (status = 200, description = "更新成功"),
        (status = 404, description = "{Entity}不存在"),
    ),
)]
pub async fn update_{entity}(
    State(service): State<Arc<{Entity}Service>>,
    Path(id): Path<Uuid>,
    Json(cmd): Json<Update{Entity}Command>,
) -> Result<Json<ApiResult<()>>> {
    service.update_{entity}(id, cmd).await?;
    Ok(Json(ApiResult::success(())))
}

/// 删除{Entity}
/// 
/// 删除指定的{Entity}
#[utoipa::path(
    delete,
    path = "/api/{entities}/{id}",
    tag = "{entities}",
    params(
        ("id" = String, Path, description = "{Entity}ID"),
    ),
    responses(
        (status = 200, description = "删除成功"),
        (status = 404, description = "{Entity}不存在"),
    ),
)]
pub async fn delete_{entity}(
    State(service): State<Arc<{Entity}Service>>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResult<()>>> {
    service.delete_{entity}(id).await?;
    Ok(Json(ApiResult::success(())))
}

/// 获取{Entity}列表
/// 
/// 分页获取{Entity}列表
#[utoipa::path(
    get,
    path = "/api/{entities}",
    tag = "{entities}",
    params(
        ("page" = u32, Query, description = "页码，从1开始"),
        ("page_size" = u32, Query, description = "每页数量"),
    ),
    responses(
        (status = 200, description = "获取成功"),
    ),
)]
pub async fn list_{entities}(
    State(service): State<Arc<{Entity}Service>>,
    Query(params): Query<ListParams>,
) -> Result<Json<ApiResult<Vec<serde_json::Value>>>> {
    let page = params.page.unwrap_or(1);
    let page_size = params.page_size.unwrap_or(10);
    let entities = service.list_{entities}(page, page_size).await?;
    
    let result: Vec<serde_json::Value> = entities
        .into_iter()
        .map(|e| serde_json::json!({
            "id": e.id,
            // 其他字段...
        }))
        .collect();
    
    Ok(Json(ApiResult::success(result)))
}

/// 注册{Entity}路由
pub fn routes() -> Router {
    Router::new()
        .route("/api/{entities}", post(create_{entity}))
        .route("/api/{entities}", get(list_{entities}))
        .route("/api/{entities}/{id}", get(get_{entity}))
        .route("/api/{entities}/{id}", put(update_{entity}))
        .route("/api/{entities}/{id}", delete(delete_{entity}))
}
```

**HTTP 方法使用指南：**

- **GET** (`get`)：用于查询操作，不修改数据
- **POST** (`post`)：用于创建新资源
- **PUT** (`put`)：用于完整更新资源（替换整个资源）
- **PATCH** (`patch`)：用于部分更新资源（只更新指定字段）
- **DELETE** (`delete`)：用于删除资源

### 常用命令

```bash
# 构建项目
cargo build

# 运行项目
cargo run --bin api-host

# 运行测试
cargo test

# 检查代码（不编译）
cargo check

# 格式化代码
cargo fmt

# 代码检查
cargo clippy

# 运行数据库迁移
sqlx migrate run

# 回滚迁移
sqlx migrate revert
```

### 依赖注入完整示例

**在api-host/src/app.rs中**：

```rust
use std::sync::Arc;
use axum::Router;

// 定义应用状态
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService>,
    pub product_service: Arc<ProductService>,
}

pub async fn create_app() -> Result<Router<AppState>> {
    // 1. 获取基础设施
    let db_pool = get_database_pool();
    
    // 2. 创建Repository
    let user_repo = Arc::new(SqlxUserRepository::new(db_pool.clone()));
    let product_repo = Arc::new(SqlxProductRepository::new(db_pool.clone()));
    
    // 3. 创建Service
    let password_service = Arc::new(Argon2PasswordService::new());
    let user_service = Arc::new(UserService::new(
        user_repo.clone(),
        password_service,
    ));
    let product_service = Arc::new(ProductService::new(product_repo));
    
    // 4. 创建应用状态
    let state = AppState {
        user_service,
        product_service,
    };
    
    // 5. 创建路由
    let app = Router::new()
        .merge(routes::user::routes())
        .merge(routes::product::routes())
        .with_state(state);  // 注入状态
    
    Ok(app)
}
```

**在路由中使用State**：

```rust
use axum::extract::State;

async fn create_product(
    State(state): State<AppState>,  // 提取状态
    Json(cmd): Json<CreateProductCommand>,
) -> Result<Json<ApiResult<Uuid>>> {
    let id = state.product_service.create_product(cmd).await?;
    Ok(Json(ApiResult::success(id)))
}
```

---

## 总结

本文档详细说明了在Rust-Api项目框架下进行开发的完整流程和注意事项。遵循这些指导原则，可以确保代码质量、可维护性和一致性。

**核心原则**：
1. ✅ 清晰的层次划分
2. ✅ 依赖倒置（接口定义在上层，实现在下层）
3. ✅ 单一职责（每个模块职责单一）
4. ✅ 类型安全（充分利用Rust类型系统）
5. ✅ 错误处理（统一的错误处理机制）

**开发流程**：
1. 定义领域模型（domain）
2. 定义Repository接口（shared）
3. 实现Repository（infrastructure）
4. 实现Service（application）
5. 定义路由（api-host）
6. 组装依赖（api-host）

遵循这个流程，可以高效、规范地开发新功能。

**下一步**：
- 阅读 [ARCHITECTURE_ANALYSIS(架构分析与依赖关系).md](./ARCHITECTURE_ANALYSIS(架构分析与依赖关系).md) 了解架构设计
- 阅读 [README.md](./README.md) 了解项目概述
- 查看示例代码：`domain/src/user.rs`、`application/src/user_service.rs`
