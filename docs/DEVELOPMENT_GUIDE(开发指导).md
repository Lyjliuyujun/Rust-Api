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
9. [预留模块使用指南](#预留模块使用指南)
10. [关键注意事项](#关键注意事项)
11. [配置和生效方法](#配置和生效方法)
12. [常见问题解答](#常见问题解答)

---

## 项目架构概述

### 项目结构

```
Rust-Api/
├── Cargo.toml              # 工作空间配置文件
├── shared/                  # 共享模块（接口定义、类型、错误处理、雪花ID）
├── application/             # 应用服务层（Service实现）
├── infrastructure/         # 基础设施层（Repository trait定义和实现、数据库、缓存、工具实现）
└── api-host/                # API入口（HTTP服务、路由、中间件、启动引导）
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
- `types.rs` - 共享类型定义（EntityId、Pagination、PaginatedResponse）
- `result.rs` - API统一响应格式
- `crypto.rs` - 密码服务接口定义（trait）
- `snowflake.rs` - 雪花ID生成器（`init_snowflake_generator()`、`generate_snowflake_id()`、`next_id()`）
- `cache.rs` - 缓存服务接口定义（trait）

**关键点**：
- ✅ 不包含业务逻辑
- ✅ 定义接口（trait），不实现具体逻辑
- ✅ 可以被所有其他模块依赖
- ✅ 不依赖业务模块（application、infrastructure等）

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

---

### 3. application（应用服务层）

**职责**：实现业务流程编排，协调领域模型和基础设施

**位置**：`application/src/`

**主要文件**：
- `lib.rs` - 模块导出，导出 Service 和 Command 类型
- `service/base_service.rs` - 基础服务接口（IBaseService trait、BaseService、BaseServiceSystem，当前未使用）
- `service/sys_user/service.rs` - 系统用户服务（SysUserService，不使用 trait，直接使用 `infrastructure::SysUserRepository`）
- `service/sys_role/service.rs` - 系统角色服务（SysRoleService，不使用 trait）

**重要说明**：
- ⚠️ **Repository trait 定义在 infrastructure 层**，Service 文件中直接使用 `use infrastructure::{Entity}Repository;` 导入使用
- ⚠️ **Service 不使用 trait**：当前项目中各实体的 Service 采用独立实现方式，不使用 trait（但都实现 `IBaseService` trait 提供通用能力）
- ⚠️ **Repository 设计差异**：`sys_user` 使用 trait（`Arc<dyn SysUserRepository>`），`sys_role` 使用具体类型（`Arc<DieselSysRoleRepository>`）。这是**有意为之**，用于展示两种方式，开发者可根据需求选择。
- ⚠️ **不需要在 `lib.rs` 中重新导出**：Repository trait 直接在 Service 文件中导入即可
- ✅ 新代码应直接从 `infrastructure` 导入 Repository trait
- ✅ **所有 Service 都应实现 `IBaseService` trait**：提供统一的缓存等通用能力

**关键点**：
- ✅ 负责业务流程编排和事务管理
- ✅ 通过依赖注入获取Repository和工具服务
- ✅ 所有方法都是异步的（async fn）
- ✅ 使用雪花ID生成器生成实体ID（i64）
- ✅ 业务规则验证在Service层进行
- ⚠️ **Service 不使用 trait**：当前项目中各实体的 Service 采用独立实现方式，不使用 trait（如 `SysUserService`、`SysRoleService` 都是具体结构体）
- ⚠️ **Repository 使用 trait**：Repository 使用 trait 定义接口（如 `SysUserRepository` trait），便于测试和替换实现

**示例代码结构**：
```rust
// application/src/service/sys_user/service.rs
use shared::{Result, next_id};
use infrastructure::SysUserRepository;
use shared::PasswordService;
use super::base_service::{IBaseService, BaseService};

pub struct SysUserService {
    user_repo: Arc<dyn SysUserRepository>,
    password_service: Arc<dyn PasswordService>,
    base_service: BaseService,  // 组合 BaseService
}

impl SysUserService {
    pub fn new(
        user_repo: Arc<dyn SysUserRepository>,
        password_service: Arc<dyn PasswordService>,
    ) -> Self {
        Self {
            user_repo,
            password_service,
            base_service: BaseService::new(),  // 初始化 BaseService
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<CacheService> {
        self.base_service.get_cache()
    }
    
    pub async fn create_user(&self, cmd: CreateSysUserCommand) -> Result<i64> {
        // 1. 生成雪花ID
        let id = next_id()?;
        
        // 2. 密码加密
        let password_hash = self.password_service.hash_password(&cmd.password).await?;
        
        // 3. 创建实体（使用 infrastructure 的模型）
        let user = SysUser { id, ... };
        
        // 4. 调用Repository保存
        self.user_repo.save(user).await?;
        
        Ok(id)
    }
}

// 实现 IBaseService trait
impl IBaseService for SysUserService {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(self.cache())
    }
}
```

---

### 4. infrastructure（基础设施层）

**职责**：提供技术基础设施的具体实现

**位置**：`infrastructure/src/`

**主要文件**：
- `config/` - 配置管理模块（AppConfig、DatabaseConfig、RedisConfig、ServerConfig、SwaggerConfig、SnowflakeConfig）
- `logging.rs` - 日志初始化
- `database.rs` - 数据库连接池（Diesel，支持读写分离）
- `cache.rs` - 缓存服务实现（多级缓存：本地+Redis）
- `crypto.rs` - 密码服务实现（Argon2PasswordService）
- `http_client.rs` - HTTP客户端
- `schema.rs` - Diesel schema定义（`diesel::table!` 宏）
- `models/` - 业务模型（SysUser、SysRole 等 Diesel 模型）
- `repository/sys_user/repository.rs` - 用户Repository实现（DieselSysUserRepository）
- `repository/sys_role/repository.rs` - 角色Repository实现（DieselSysRoleRepository）

**关键点**：
- ✅ **定义 Repository trait**：Repository trait 定义在 infrastructure 层（如 `SysUserRepository` trait）
- ✅ 实现 Repository trait：提供 Repository 的具体实现（如 `DieselSysUserRepository`）
- ✅ 实现 shared 模块定义的接口（如 `PasswordService`、`CacheService`）
- ✅ 包含所有技术细节（数据库操作、缓存操作等）
- ✅ 不包含业务逻辑

**示例代码结构**：
```rust
// infrastructure/src/repository/sys_user/repository.rs
use diesel::prelude::*;
use infrastructure::schema::sys_user;
use infrastructure::models::SysUser;

pub struct DieselSysUserRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysUserRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysUserRepository for DieselSysUserRepository {
    async fn save(&self, user: SysUser) -> Result<()> {
        // 使用 Diesel 进行数据库操作
        let mut conn = self.pool.get()?;
        diesel::insert_into(sys_user::table)
            .values(&user)
            .execute(&mut conn)?;
        Ok(())
    }
}
```

---

### 5. api-host（API入口）

**职责**：HTTP服务入口，路由定义，中间件

**位置**：`api-host/src/`

**主要文件**：
- `main.rs` - 程序入口（调用 bootstrap、create_app、start_server）
- `bootstrap.rs` - 应用启动引导（初始化日志、配置、数据库、缓存、雪花ID）
- `server.rs` - HTTP服务器启动（启动 Axum 服务器，支持自动打开 Swagger UI）
- `app.rs` - 应用组装（创建路由和中间件）
- `openapi.rs` - OpenAPI文档定义
- `macros.rs` - 路由宏定义（简化 OpenAPI 注解）
- `routes/` - 路由定义（sys_user/、sys_role/ 目录结构）
- `middleware/` - 中间件实现

**关键点**：
- ✅ 组装所有依赖（Repository、Service等）
- ✅ 定义HTTP路由和处理器
- ✅ 应用中间件（认证、日志等）
- ✅ 处理HTTP请求和响应

**示例代码结构**：
```rust
// api-host/src/routes/sys_user/handlers.rs
use axum::{extract::State, Json};
use shared::ApiResult;
use application::CreateSysUserCommand;
use crate::state::AppState;

pub async fn create_user(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysUserCommand>,
) -> Json<ApiResult<i64>> {
    // 通过 State 注入获取服务实例（避免重复创建）
    match state.user_service.create_user(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

// api-host/src/routes/sys_user/mod.rs
pub mod handlers;
pub use handlers::*;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/sys/users", post(create_user))
        .route("/api/sys/users/{id}", get(get_user))
        // ...
}
```

---

## 模块间依赖关系

### 依赖关系图

```
api-host
  ├── application (使用Service)
  │     ├── shared (使用类型、错误处理、接口)
  │     └── infrastructure (使用Repository trait和模型)
  ├── infrastructure (定义Repository trait并实现、提供工具)
  │     └── shared (使用类型、错误处理、接口)
  └── shared (使用类型、错误处理)

application
  ├── shared (使用类型、错误处理、接口)
  └── infrastructure (使用Repository trait和模型)

infrastructure
  └── shared (使用类型、错误处理、接口)
```

### 依赖规则

1. **shared** 不依赖业务模块（只依赖标准库和基础工具库）
2. **application** 可以依赖 `shared`、`infrastructure`（使用 infrastructure 的模型和 Repository trait）
   - ⚠️ **注意**：Repository trait 定义在 infrastructure 层，Service 文件中直接使用 `use infrastructure::{Entity}Repository;` 导入
3. **infrastructure** 可以依赖 `shared`（定义 Repository trait 和实现）
4. **api-host** 可以依赖所有模块（负责组装）

### 为什么这样设计？

- **避免循环依赖**：虽然 infrastructure 定义 Repository trait，但 application 可以依赖 infrastructure 来使用这些 trait
- **依赖倒置**：Repository trait 定义在 infrastructure 层，但通过 trait 实现了解耦
- **清晰边界**：每层职责明确，易于维护
- **Repository trait 位置**：定义在 infrastructure 层，因为需要依赖 infrastructure 的模型（如 `SysUser`）

---

## 开发新业务功能完整流程

假设我们要实现一个"商品（Product）"业务功能。

### 步骤1：定义Diesel模型和Schema（infrastructure层）

**文件位置**：`infrastructure/src/models/sys_product.rs` 和 `infrastructure/src/schema.rs`

**操作步骤**：

1. 在 `infrastructure/src/schema.rs` 中定义表结构

```rust
// infrastructure/src/schema.rs
diesel::table! {
    sys_product (id) {
        id -> BigInt,
        created_user_id -> Nullable<BigInt>,
        created_user_name -> Nullable<VarChar>,
        created_time -> Nullable<Timestamptz>,
        version -> BigInt,
        is_deleted -> Bool,
        owner_id -> Nullable<BigInt>,
        owner_org_id -> Nullable<BigInt>,
        updated_user_id -> Nullable<BigInt>,
        updated_user_name -> Nullable<VarChar>,
        updated_time -> Nullable<Timestamptz>,
        name -> VarChar,
        description -> Nullable<Text>,
        price -> Numeric,
        stock -> Integer,
        status -> Integer,
    }
}
```

2. 在 `infrastructure/src/models/sys_product.rs` 中定义模型

```rust
// infrastructure/src/models/sys_product.rs
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::sys_product;

#[derive(Debug, Clone, Queryable, Insertable, AsChangeset, Serialize, Deserialize)]
#[diesel(table_name = sys_product)]
pub struct SysProduct {
    pub id: i64,
    pub created_user_id: Option<i64>,
    pub created_user_name: Option<String>,
    pub created_time: Option<chrono::DateTime<chrono::Utc>>,
    pub version: i64,
    pub is_deleted: bool,
    pub owner_id: Option<i64>,
    pub owner_org_id: Option<i64>,
    pub updated_user_id: Option<i64>,
    pub updated_user_name: Option<String>,
    pub updated_time: Option<chrono::DateTime<chrono::Utc>>,
    pub name: String,
    pub description: Option<String>,
    pub price: rust_decimal::Decimal,
    pub stock: i32,
    pub status: i32,
}
```

3. 在 `infrastructure/src/models/mod.rs` 中导出

```rust
// infrastructure/src/models/mod.rs
pub mod sys_user;
pub mod sys_role;
pub mod sys_product;  // 新增

pub use sys_product::SysProduct;  // 新增
```

**关键注意事项**：

- ✅ 使用 `i64` 作为主键（雪花ID）
- ✅ 包含完整的审计字段（created_user_id、created_time、updated_user_id、updated_time）
- ✅ 包含乐观锁版本号（version）
- ✅ 包含逻辑删除标记（is_deleted）
- ✅ 使用 Diesel 的 `Queryable`、`Insertable`、`AsChangeset` derive

---

### 步骤2：定义Repository接口（infrastructure层）

**文件位置**：`infrastructure/src/repository/sys_product/mod.rs`

**重要说明**：
- ⚠️ **Repository trait 定义在 infrastructure 层**，不在 application 层
- ⚠️ Service 文件中直接使用 `use infrastructure::{Entity}Repository;` 导入 Repository trait
- ✅ 新代码应直接在 infrastructure 层定义 Repository trait

**操作步骤**：

1. 创建目录和文件 `infrastructure/src/repository/sys_product/mod.rs`
2. 在 `infrastructure/src/repository/sys_product/mod.rs` 中定义 SysProductRepository trait

**代码示例**：

```rust
// infrastructure/src/repository/sys_product/mod.rs
pub mod repository;

use async_trait::async_trait;
use shared::Result;
use crate::models::SysProduct;

/// 商品Repository trait
#[async_trait]
pub trait SysProductRepository: Send + Sync {
    async fn save(&self, product: SysProduct) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysProduct>>;
    async fn find_by_name(&self, name: &str) -> Result<Option<SysProduct>>;
    async fn find_all(&self, page: u32, page_size: u32) -> Result<Vec<SysProduct>>;
    async fn delete(&self, id: i64) -> Result<()>;
}

pub use repository::DieselSysProductRepository;
```

2. 在 `infrastructure/src/repository/mod.rs` 中导出

```rust
// infrastructure/src/repository/mod.rs
pub mod sys_user;
pub mod sys_role;
pub mod sys_product;  // 新增

pub use sys_product::{DieselSysProductRepository, SysProductRepository};  // 新增
```

3. 在 `infrastructure/src/lib.rs` 中导出（可选，用于向后兼容）

```rust
// infrastructure/src/lib.rs
pub use repository::{
    DieselSysUserRepository, 
    DieselSysRoleRepository,
    DieselSysProductRepository,  // 新增
    SysUserRepository,
    SysProductRepository,  // 新增
};
```

4. 在 Service 中直接导入 Repository trait

```rust
// application/src/service/sys_product/service.rs
use infrastructure::SysProductRepository;  // 直接从 infrastructure 导入
```

**关键注意事项**：

- ✅ trait方法必须是 `async fn`
- ✅ trait必须标记 `Send + Sync`（多线程安全）
- ✅ 使用 `#[async_trait]` 宏
- ✅ 返回类型使用 `Result<T>` 或 `Result<Option<T>>`
- ✅ **Repository trait 定义在 infrastructure 层**，不在 application 层
- ✅ 新代码应直接从 `infrastructure` 导入 Repository trait

---

### 步骤3：实现Repository（infrastructure层）

**文件位置**：`infrastructure/src/repository/sys_product/repository.rs`

**操作步骤**：

1. 创建目录和文件 `infrastructure/src/repository/sys_product/repository.rs`

**代码示例**：

```rust
// infrastructure/src/repository/sys_product/repository.rs
use async_trait::async_trait;
use std::sync::Arc;
use diesel::prelude::*;
use shared::Result;
use infrastructure::SysProductRepository;
use crate::database::DatabasePool;
use crate::models::SysProduct;
use crate::schema::sys_product;

pub struct DieselSysProductRepository {
    pool: Arc<DatabasePool>,
}

impl DieselSysProductRepository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SysProductRepository for DieselSysProductRepository {
    async fn save(&self, product: SysProduct) -> Result<()> {
        let mut conn = self.pool.get()?;
        
        diesel::insert_into(sys_product::table)
            .values(&product)
            .on_conflict(sys_product::id)
            .do_update()
            .set((
                sys_product::name.eq(&product.name),
                sys_product::description.eq(&product.description),
                sys_product::price.eq(&product.price),
                sys_product::stock.eq(&product.stock),
                sys_product::status.eq(&product.status),
                sys_product::updated_time.eq(chrono::Utc::now()),
            ))
            .execute(&mut conn)
            .map_err(|e| shared::AppError::Database(anyhow::anyhow!("数据库操作失败: {}", e)))?;
        
        Ok(())
    }
    
    async fn find_by_id(&self, id: i64) -> Result<Option<SysProduct>> {
        let mut conn = self.pool.get()?;
        
        let product = sys_product::table
            .filter(sys_product::id.eq(id))
            .filter(sys_product::is_deleted.eq(false))
            .first::<SysProduct>(&mut conn)
            .optional()
            .map_err(|e| shared::AppError::Database(anyhow::anyhow!("查询失败: {}", e)))?;
        
        Ok(product)
    }
    
    async fn find_by_name(&self, name: &str) -> Result<Option<SysProduct>> {
        let mut conn = self.pool.get()?;
        
        let product = sys_product::table
            .filter(sys_product::name.eq(name))
            .filter(sys_product::is_deleted.eq(false))
            .first::<SysProduct>(&mut conn)
            .optional()
            .map_err(|e| shared::AppError::Database(anyhow::anyhow!("查询失败: {}", e)))?;
        
        Ok(product)
    }
    
    async fn find_all(&self, page: u32, page_size: u32) -> Result<Vec<SysProduct>> {
        let mut conn = self.pool.get()?;
        let offset = ((page - 1) * page_size) as i64;
        
        let products = sys_product::table
            .filter(sys_product::is_deleted.eq(false))
            .limit(page_size as i64)
            .offset(offset)
            .load::<SysProduct>(&mut conn)
            .map_err(|e| shared::AppError::Database(anyhow::anyhow!("查询失败: {}", e)))?;
        
        Ok(products)
    }
    
    async fn delete(&self, id: i64) -> Result<()> {
        let mut conn = self.pool.get()?;
        
        diesel::update(sys_product::table.filter(sys_product::id.eq(id)))
            .set(sys_product::is_deleted.eq(true))
            .execute(&mut conn)
            .map_err(|e| shared::AppError::Database(anyhow::anyhow!("删除失败: {}", e)))?;
        
        Ok(())
    }
}
```

2. 在 `infrastructure/src/repository/sys_product/mod.rs` 中导出

```rust
// infrastructure/src/repository/sys_product/mod.rs
pub mod repository;
pub use repository::DieselSysProductRepository;
```

3. 在 `infrastructure/src/repository/mod.rs` 中注册

```rust
// infrastructure/src/repository/mod.rs
pub mod sys_user;
pub mod sys_role;
pub mod sys_product;  // 新增

pub use sys_product::DieselSysProductRepository;  // 新增
```

4. 在 `infrastructure/src/lib.rs` 中导出

```rust
// infrastructure/src/lib.rs
pub use repository::{
    DieselSysUserRepository, 
    DieselSysRoleRepository,
    DieselSysProductRepository,  // 新增
};
```

**关键注意事项**：

- ✅ 使用 `#[async_trait]` 实现trait
- ✅ 使用 BaseRepository 工具函数：`get_read_conn()` 进行读操作，`get_write_conn()` 进行写操作
- ✅ 使用 `map_db_error()` 统一错误转换：数据库错误 → `shared::AppError::Internal`
- ✅ 使用参数化查询防止SQL注入
- ✅ 所有 Repository 实现都应使用 BaseRepository 工具函数，减少重复代码

---

### 步骤4：实现Service（application层）

**文件位置**：`application/src/service/sys_product/service.rs`

**操作步骤**：

1. 创建目录和文件 `application/src/service/sys_product/service.rs`

**代码示例**：

```rust
// application/src/service/sys_product/service.rs
use std::sync::Arc;
use shared::{Result, next_id};
use infrastructure::SysProductRepository;
use infrastructure::models::SysProduct;

/// 创建商品命令
#[derive(Debug, serde::Deserialize)]
pub struct CreateSysProductCommand {
    pub name: String,
    pub description: Option<String>,
    pub price: rust_decimal::Decimal,
    pub stock: i32,
}

/// 更新商品库存命令
#[derive(Debug, serde::Deserialize)]
pub struct UpdateStockCommand {
    pub product_id: i64,
    pub quantity: i32,
}

/// 商品服务
pub struct SysProductService {
    product_repo: Arc<dyn SysProductRepository>,
}

impl SysProductService {
    pub fn new(product_repo: Arc<dyn SysProductRepository>) -> Self {
        Self { product_repo }
    }
    
    /// 创建商品
    pub async fn create_product(&self, cmd: CreateSysProductCommand) -> Result<i64> {
        // 1. 业务规则验证
        if cmd.name.is_empty() {
            return Err(shared::AppError::Business("商品名称不能为空".to_string()));
        }
        if cmd.price <= rust_decimal::Decimal::ZERO {
            return Err(shared::AppError::Business("商品价格必须大于0".to_string()));
        }
        
        // 2. 生成雪花ID
        let id = next_id()?;
        
        // 3. 创建实体（使用 infrastructure 的模型）
        let product = SysProduct {
            id,
            created_user_id: None,
            created_user_name: None,
            created_time: Some(chrono::Utc::now()),
            version: 1,
            is_deleted: false,
            owner_id: None,
            owner_org_id: None,
            updated_user_id: None,
            updated_user_name: None,
            updated_time: Some(chrono::Utc::now()),
            name: cmd.name,
            description: cmd.description,
            price: cmd.price,
            stock: cmd.stock,
            status: 0, // 0: Draft, 1: Published, 2: Archived
        };
        
        // 4. 保存到数据库
        self.product_repo.save(product).await?;
        
        Ok(id)
    }
    
    /// 根据ID获取商品
    pub async fn get_product_by_id(&self, id: i64) -> Result<Option<SysProduct>> {
        self.product_repo.find_by_id(id).await
    }
    
    /// 更新商品库存
    pub async fn update_stock(&self, cmd: UpdateStockCommand) -> Result<()> {
        // 1. 获取商品
        let mut product = self.product_repo
            .find_by_id(cmd.product_id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("商品 {} 不存在", cmd.product_id)))?;
        
        // 2. 业务规则验证
        if product.status != 1 { // 1: Published
            return Err(shared::AppError::Business("只能更新已发布商品的库存".to_string()));
        }
        
        // 3. 更新库存
        product.stock = cmd.quantity;
        product.updated_time = Some(chrono::Utc::now());
        product.version += 1; // 乐观锁版本号递增
        
        // 4. 保存更新
        self.product_repo.save(product).await?;
        
        Ok(())
    }
    
    /// 发布商品
    pub async fn publish_product(&self, id: i64) -> Result<()> {
        let mut product = self.product_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("商品 {} 不存在", id)))?;
        
        if product.status != 0 { // 0: Draft
            return Err(shared::AppError::Business("只能发布草稿状态的商品".to_string()));
        }
        
        product.status = 1; // 1: Published
        product.updated_time = Some(chrono::Utc::now());
        product.version += 1;
        
        self.product_repo.save(product).await?;
        
        Ok(())
    }
    
    /// 获取商品列表（分页）
    pub async fn list_products(&self, page: u32, page_size: u32) -> Result<Vec<SysProduct>> {
        self.product_repo.find_all(page, page_size).await
    }
}
```

2. 在 `application/src/service/sys_product/mod.rs` 中导出

```rust
// application/src/service/sys_product/mod.rs
pub mod service;
pub use service::{SysProductService, CreateSysProductCommand, UpdateStockCommand};
```

3. 在 `application/src/service/mod.rs` 中注册

```rust
// application/src/service/mod.rs
pub mod base_service;
pub mod sys_user;
pub mod sys_role;
pub mod sys_product;  // 新增

pub use sys_product::{SysProductService, CreateSysProductCommand, UpdateStockCommand};  // 新增
```

4. 在 `application/src/lib.rs` 中导出

```rust
// application/src/lib.rs
pub use service::sys_product::{SysProductService, CreateSysProductCommand, UpdateStockCommand};  // 新增
```

**关键注意事项**：

- ✅ 业务规则验证在Service层进行
- ✅ Service负责流程编排：生成ID → 业务规则验证 → 调用Repository保存
- ✅ 通过构造函数注入依赖（Repository 可使用 trait 或具体类型，Service 不使用 Service trait）
- ✅ 所有方法都是 `async fn`
- ✅ 错误处理使用 `?` 操作符传播
- ✅ **Service 不使用 Service trait**：直接使用具体结构体（如 `SysUserService`），不使用 Service trait
- ✅ **Service 实现 IBaseService**：所有 Service 都实现 `IBaseService` trait 并组合 `BaseService`，提供统一的缓存等通用能力
- ✅ **Repository 设计差异**：`sys_user` 使用 trait（`Arc<dyn SysUserRepository>`），`sys_role` 使用具体类型（`Arc<DieselSysRoleRepository>`）。这是**有意展示两种方式**。

---

### 步骤5：创建数据库迁移

**文件位置**：`migrations/YYYYMMDDHHMMSS_create_sys_product_table/`

**操作步骤**：

1. 安装 diesel-cli（如果还没有）

```bash
cargo install diesel_cli --no-default-features --features postgres
```

2. 生成迁移文件

```bash
diesel migration generate create_sys_product_table
```

3. 编写迁移 SQL

```sql
-- migrations/YYYYMMDDHHMMSS_create_sys_product_table/up.sql
CREATE TABLE sys_product (
    id BIGINT PRIMARY KEY,
    created_user_id BIGINT,
    created_user_name VARCHAR(50),
    created_time TIMESTAMPTZ,
    version BIGINT NOT NULL DEFAULT 1,
    is_deleted BOOLEAN NOT NULL DEFAULT false,
    owner_id BIGINT,
    owner_org_id BIGINT,
    updated_user_id BIGINT,
    updated_user_name VARCHAR(50),
    updated_time TIMESTAMPTZ,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    price NUMERIC(10, 2) NOT NULL,
    stock INTEGER NOT NULL DEFAULT 0,
    status INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_sys_product_name ON sys_product(name) WHERE is_deleted = false;
CREATE INDEX idx_sys_product_status ON sys_product(status) WHERE is_deleted = false;
```

```sql
-- migrations/YYYYMMDDHHMMSS_create_sys_product_table/down.sql
DROP INDEX IF EXISTS idx_sys_product_status;
DROP INDEX IF EXISTS idx_sys_product_name;
DROP TABLE IF EXISTS sys_product;
```

4. 运行迁移

```bash
# Windows PowerShell
$env:DATABASE_URL="postgresql://postgres:postgres@localhost:5432/rust_api"
diesel migration run

# Linux/macOS
export DATABASE_URL="postgresql://postgres:postgres@localhost:5432/rust_api"
diesel migration run
```

### 步骤6：定义路由和处理器（api-host层）

**文件位置**：`api-host/src/routes/sys_product/handlers.rs`

**操作步骤**：

1. 创建目录和文件 `api-host/src/routes/sys_product/handlers.rs`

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
// api-host/src/routes/sys_product/handlers.rs
use axum::{
    Router,
    routing::{get, post, put, delete},
    Json,
    extract::Path,
};
use shared::{ApiResult, Result};
use application::{SysProductService, CreateSysProductCommand, UpdateStockCommand};
use infrastructure::{get_database_pool, DieselSysProductRepository};
use std::sync::Arc;

/// 创建商品
/// 
/// 创建一个新商品
#[utoipa::path(
    post,
    path = "/api/sys/products",
    tag = "sys-products",
    request_body = CreateSysProductCommand,
    responses(
        (status = 200, description = "商品创建成功"),
    ),
)]
pub async fn create_product(
    State(state): State<AppState>,
    Json(cmd): Json<CreateSysProductCommand>,
) -> Json<ApiResult<i64>> {
    // 使用注入的服务实例（通过 State<AppState>）
    match state.product_service.create_product(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 获取商品信息
/// 
/// 根据商品ID获取商品详细信息
#[utoipa::path(
    get,
    path = "/api/sys/products/{id}",
    tag = "sys-products",
    params(
        ("id" = i64, Path, description = "商品ID"),
    ),
    responses(
        (status = 200, description = "获取成功"),
        (status = 404, description = "商品不存在"),
    ),
)]
pub async fn get_product(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<serde_json::Value>> {
    match state.product_service.get_product_by_id(id).await {
        Ok(Some(product)) => Json(ApiResult::success(serde_json::json!(product))),
        Ok(None) => Json(ApiResult::error(404, format!("商品 {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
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
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<UpdateStockCommand>,
) -> Json<ApiResult<()>> {
    match state.product_service.update_stock(cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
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
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.product_service.delete_product(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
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
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> Json<ApiResult<serde_json::Value>> {
    let page = params.page.unwrap_or(1);
    let page_size = params.page_size.unwrap_or(10);
    match state.product_service.list_products(page, page_size).await {
        Ok(products) => {
            let result: Vec<serde_json::Value> = products
                .into_iter()
                .map(|p| serde_json::json!({
                    "id": p.id,
                    "name": p.name,
                    "price": p.price,
                    "stock": p.stock,
                }))
                .collect();
            Json(ApiResult::success(result))
        },
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册商品路由
pub fn routes() -> Router<AppState> {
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

2. 在 `api-host/src/routes/sys_product/mod.rs` 中导出

```rust
// api-host/src/routes/sys_product/mod.rs
pub mod handlers;
pub use handlers::*;
```

3. 在 `api-host/src/routes/mod.rs` 中注册

```rust
// api-host/src/routes/mod.rs
pub mod sys_user;
pub mod sys_role;
pub mod sys_product;  // 新增
```

4. 在 `api-host/src/openapi.rs` 中注册路径（用于 Swagger 文档）

```rust
// api-host/src/openapi.rs
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::routes::sys_user::create_user,
        crate::routes::sys_user::get_user,
        crate::routes::sys_role::create_role,
        crate::routes::sys_role::get_role,
        // 新增：商品相关路径
        crate::routes::sys_product::create_product,
        crate::routes::sys_product::get_product,
        crate::routes::sys_product::update_stock,
        crate::routes::sys_product::delete_product,
        crate::routes::sys_product::list_products,
    ),
    components(schemas(
        // 可以在这里添加其他需要显示的 Schema
    )),
    tags(
        (name = "sys-users", description = "系统用户管理相关接口"),
        (name = "sys-roles", description = "系统角色管理相关接口"),
        (name = "sys-products", description = "商品管理相关接口"),  // 新增
    ),
)]
pub struct ApiDoc;

impl ApiDoc {
    pub fn openapi() -> utoipa::openapi::OpenApi {
        <ApiDoc as utoipa::OpenApi>::openapi()
    }
}
```

5. 在 `api-host/src/app.rs` 中合并路由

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
        .merge(routes::sys_user::routes())
        .merge(routes::sys_role::routes())
        .merge(routes::sys_product::routes())  // 新增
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

- ✅ 使用 `State<AppState>` 提取器注入服务实例（避免重复创建，提升性能）
- ✅ 使用 `Json` 提取器处理JSON请求体
- ✅ 使用 `Path` 提取器获取路径参数
- ✅ 返回统一的 `ApiResult<T>` 格式
- ✅ 错误自动转换为HTTP状态码
- ✅ 所有服务实例在 `AppState::new()` 中创建，通过 `with_state()` 注入到 Router

---

**注意**：项目采用**State 注入模式**，在 `app.rs` 中创建 `AppState`（包含所有服务实例），通过 `State<AppState>` 注入到路由处理器，避免每个请求都重复创建服务，提升性能。适合高 QPS 场景。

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

### 当前 auth 中间件状态

**文件位置**：`api-host/src/middleware/auth.rs`

**当前实现**：
```rust
pub async fn auth_middleware(
    request: Request,
    next: Next,
) -> Response {
    // TODO: 实现JWT验证逻辑
    info!("认证中间件: {}", request.uri());
    next.run(request).await
}
```

**重要说明**：
- ⚠️ **当前为占位实现**：auth 中间件目前仅记录日志并透传请求，**未实现 JWT 验证逻辑**
- ⚠️ **生产环境必须实现**：在生产环境部署前，必须实现完整的 JWT 验证逻辑
- ✅ **后续将继续完善**：计划实现基于 JWT 的认证机制，包括：
  - Token 提取（从 Header 或 Cookie）
  - Token 验证（签名、过期时间等）
  - 用户信息注入到请求上下文
  - 权限验证（基于角色或权限）

**开发建议**：
- 开发环境可以暂时使用当前透传实现，便于快速开发和测试
- 生产环境部署前，务必实现完整的认证逻辑
- 可以参考 `shared/src/crypto.rs` 中的接口定义，在 `infrastructure` 层实现 JWT 服务

---

## 路由开发详解

### HTTP 请求方式

在 Axum 中，使用 `axum::routing` 模块提供的函数来定义不同的 HTTP 方法：

| HTTP 方法 | Axum 函数 | 典型用途 | 示例路由 |
|-----------|----------|---------|---------|
| GET | `get` | 查询资源 | `/api/sys/users/{id}` |
| POST | `post` | 创建资源 | `/api/sys/users` |
| PUT | `put` | 完整更新资源 | `/api/sys/users/{id}` |
| PATCH | `patch` | 部分更新资源 | `/api/sys/users/{id}/status` |
| DELETE | `delete` | 删除资源 | `/api/sys/users/{id}` |

**路由注册示例：**

```rust
use axum::{Router, routing::{get, post, put, delete}};

pub fn routes() -> Router {
    Router::new()
        .route("/api/sys/users", post(create_user))        // POST 创建
        .route("/api/sys/users", get(list_users))          // GET 列表
        .route("/api/sys/users/{id}", get(get_user))       // GET 单个
        .route("/api/sys/users/{id}", put(update_user))     // PUT 更新
        .route("/api/sys/users/{id}", delete(delete_user)) // DELETE 删除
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
    path = "/api/sys/users/{id}",         // 路由路径（必须与实际路径匹配）
    tag = "sys-users",                    // 分组标签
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
    path = "/api/sys/users/{id}",
    tag = "sys-users",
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
    path = "/api/sys/users",
    tag = "sys-users",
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
    path = "/api/sys/users/{id}",
    tag = "sys-users",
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
    path = "/api/sys/users/{id}",
    tag = "sys-users",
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
    path = "/api/sys/users",
    tag = "sys-users",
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
        // 系统用户相关
        crate::routes::sys_user::create_user,
        crate::routes::sys_user::get_user,
        // 系统角色相关
        crate::routes::sys_role::create_role,
        crate::routes::sys_role::get_role,
        // 其他业务模块（示例）
        crate::routes::product::create_product,
        crate::routes::product::get_product,
    ),
    components(schemas(
        // 可以添加需要显示的 Schema
    )),
    tags(
        (name = "sys-users", description = "系统用户管理相关接口"),
        (name = "sys-roles", description = "系统角色管理相关接口"),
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
    "/api/sys/users/{id}",
    "sys-users",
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
    "/api/sys/users",
    "sys-users",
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
    "/api/sys/users",
    "sys-users",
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
    "/api/sys/users/{id}",
    "sys-users",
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
    "/api/sys/users/{id}",
    "sys-users",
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
    "/api/sys/users",
    "sys-users",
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
    path = "/api/sys/users",
    tag = "sys-users",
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

## 预留模块使用指南

项目提供了预留模块（BaseRepository、BaseService）来减少重复代码，提供通用能力。

### BaseRepository（基础仓储工具）

**位置**：`infrastructure/src/repository/base_repository.rs`

**提供的工具函数**：
- `map_db_error()` - 统一错误映射
- `get_write_conn()` - 获取写连接（用于插入、更新、删除）
- `get_read_conn()` - 获取读连接（用于查询，支持读写分离）
- `PgConn` - PostgreSQL 连接类型别名

**使用方式**：

```rust
// 在 Repository 实现中导入
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn};

// 在方法中使用
async fn save(&self, entity: MyEntity) -> Result<()> {
    let pool = self.pool.clone();
    tokio::task::spawn_blocking(move || {
        let mut conn = get_write_conn(&pool)?;  // 使用工具函数
        diesel::insert_into(my_table::table)
            .values(&entity)
            .execute(&mut conn)
            .map_err(map_db_error)?;  // 使用工具函数映射错误
        Ok(())
    })
    .await
    .map_err(|e| map_db_error(e))?
}
```

**已集成示例**：
- ✅ `DieselSysUserRepository` - 已使用 BaseRepository 工具函数
- ✅ `DieselSysRoleRepository` - 已使用 BaseRepository 工具函数

### BaseService / IBaseService（基础服务）

**位置**：`application/src/service/base_service.rs`

**IBaseService trait**：定义通用服务能力（如缓存访问）

**使用方式**：

```rust
// 1. 导入 BaseService
use super::base_service::{IBaseService, BaseService};

// 2. 在 Service 结构体中组合 BaseService
pub struct MyService {
    // ... 其他字段
    base_service: BaseService,
}

// 3. 在构造函数中初始化
impl MyService {
    pub fn new(...) -> Self {
        Self {
            // ... 其他字段
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<CacheService> {
        self.base_service.get_cache()
    }
}

// 4. 实现 IBaseService trait
impl IBaseService for MyService {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(self.cache())
    }
}
```

**已集成示例**：
- ✅ `SysUserService` - 已实现 IBaseService 并组合 BaseService
- ✅ `SysRoleService` - 已实现 IBaseService 并组合 BaseService

**详细文档**：请参考 [RESERVED_MODULES_GUIDE(预留模块使用指南).md](./RESERVED_MODULES_GUIDE(预留模块使用指南).md)

---

## 关键注意事项

### 1. 错误处理

**规则**：
- ✅ 使用 `shared::Result<T>` 作为返回类型
- ✅ 使用 `?` 操作符传播错误
- ✅ 在 application 服务层使用 `AppError::Business` 表示业务错误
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

### 4. 类型安全和雪花ID

**规则**：
- ✅ 统一使用 `i64` 作为实体ID（雪花ID）
- ✅ 使用 `shared::next_id()` 或 `shared::generate_snowflake_id()` 生成ID
- ✅ 使用枚举表示状态（存储为整数）
- ✅ 充分利用Rust的类型系统

**示例**：

```rust
// ✅ 正确：使用雪花ID生成器
use shared::next_id;

pub async fn create_user(&self, cmd: CreateSysUserCommand) -> Result<i64> {
    // 生成雪花ID
    let id = next_id()?;
    
    let user = SysUser {
        id,
        // ... 其他字段
    };
    
    self.user_repo.save(user).await?;
    Ok(id)
}

// ✅ 正确：使用枚举表示状态（存储为整数）
pub enum ProductStatus {
    Draft = 0,      // 草稿
    Published = 1,  // 已发布
    Archived = 2,   // 已归档
}
```

### 5. 依赖注入和 Trait 使用策略

本项目采用了**混合的 trait 使用策略**：Repository 使用 trait（sys_user）或具体类型（sys_role），Service 不使用 Service trait，但都实现 `IBaseService` trait。

#### Repository 使用策略（两种方式展示）

**方式一：使用 Trait（sys_user）**

**设计原因**：
- ✅ **可测试性**：可以轻松创建 mock Repository 进行单元测试
- ✅ **可替换性**：可以替换不同的 Repository 实现（如测试时使用内存实现）
- ✅ **解耦**：Service 层不依赖具体的 Repository 实现
- ✅ **符合依赖倒置原则**：通过 trait 实现了解耦

**实现方式**：

```rust
// infrastructure/src/repository/sys_user/mod.rs
#[async_trait]
pub trait SysUserRepository: Send + Sync {
    async fn save(&self, user: SysUser) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<SysUser>>;
}

// application/src/service/sys_user/service.rs
pub struct SysUserService {
    user_repo: Arc<dyn SysUserRepository>,  // 使用 trait
    // ...
}
```

**方式二：使用具体类型（sys_role）**

**设计原因**：
- ✅ **更直接**：不需要 trait 对象的动态分发
- ✅ **性能略好**：避免 trait 对象的间接调用
- ✅ **简化设计**：如果不需要替换实现，直接使用具体类型更简单

**实现方式**：

```rust
// application/src/service/sys_role/service.rs
pub struct SysRoleService {
    role_repo: Arc<DieselSysRoleRepository>,  // 使用具体类型
    // ...
}
```

**设计说明**：
- ⚠️ **这是有意展示两种方式**：`sys_user` 使用 trait，`sys_role` 使用具体类型
- ✅ 开发者可以根据项目需求选择：需要测试和替换实现时用 trait，追求性能时用具体类型

#### Service 不使用 Service Trait（但实现 IBaseService）

**设计原因**：
- ✅ **简化设计**：各实体的 Service 采用独立实现方式，不需要统一的 Service trait
- ✅ **性能考虑**：避免 trait 对象的动态分发开销
- ✅ **灵活性**：每个 Service 可以根据需要定制实现，不受 trait 约束

**实现方式**：

```rust
// Service 不使用 Service trait，但实现 IBaseService
// application/src/service/sys_user/service.rs
pub struct SysUserService {  // 具体结构体，不是 Service trait
    user_repo: Arc<dyn SysUserRepository>,
    password_service: Arc<dyn PasswordService>,
    base_service: BaseService,  // 组合 BaseService
}

impl SysUserService {
    pub fn new(...) -> Self { ... }
}

// 实现 IBaseService trait（提供通用能力）
impl IBaseService for SysUserService {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(self.base_service.get_cache())
    }
}
```

#### State 注入模式（当前使用）

**在路由处理器中使用 State 注入**：

```rust
// api-host/src/routes/sys_user/handlers.rs
use axum::extract::State;
use crate::state::AppState;

pub async fn create_user(
    State(state): State<AppState>,  // 通过 State 注入服务
    Json(cmd): Json<CreateSysUserCommand>,
) -> Json<ApiResult<i64>> {
    // 使用注入的服务实例（避免重复创建）
    match state.user_service.create_user(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}
```

#### 总结对比

| 组件 | 是否使用 Trait | 原因 | 位置 |
|------|--------------|------|------|
| **Repository (sys_user)** | ✅ **使用** | 可测试性、可替换性、解耦 | trait 定义在 `infrastructure/src/repository/sys_user/mod.rs` |
| **Repository (sys_role)** | ❌ **不使用** | 展示另一种方式，更直接、性能略好 | 直接使用 `Arc<DieselSysRoleRepository>` |
| **Service** | ❌ **不使用 Service trait** | 简化设计、性能、灵活性 | 直接使用具体结构体（如 `SysUserService`） |
| **IBaseService** | ✅ **所有 Service 都实现** | 提供统一的缓存等通用能力 | 所有 Service 都实现 `IBaseService` trait |

**最佳实践**：
- ✅ **Repository**：根据需求选择 trait 或具体类型（sys_user 展示 trait 方式，sys_role 展示具体类型方式）
- ✅ **Service**：不使用 Service trait，但都实现 `IBaseService` trait 提供通用能力
- ✅ **Handler**：使用 `State<AppState>` 注入服务，避免重复创建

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
1. **安装 diesel-cli**（如果还没有）：
   ```bash
   cargo install diesel_cli --no-default-features --features postgres
   ```

2. **生成迁移文件**：
   ```bash
   diesel migration generate create_table_name
   ```

3. **编写迁移 SQL**（在生成的 `up.sql` 中）：
   ```sql
   CREATE TABLE sys_product (
       id BIGINT PRIMARY KEY,  -- 使用雪花ID（i64）
       -- ... 其他字段
   );
   ```

4. **运行迁移**：
   ```bash
   # Windows PowerShell
   $env:DATABASE_URL="postgresql://postgres:postgres@localhost:5432/rust_api"
   diesel migration run
   
   # Linux/macOS
   export DATABASE_URL="postgresql://postgres:postgres@localhost:5432/rust_api"
   diesel migration run
   ```

5. **在 `infrastructure/src/schema.rs` 中定义表结构**（使用 `diesel::table!` 宏）

6. **在 `infrastructure/src/models/` 中创建模型**

7. **在Repository实现中添加对应的数据库操作**

**重要提示**：
- ⚠️ Diesel 采用 **Migration First** 模式，不会自动创建表
- ⚠️ 必须先运行迁移创建表，然后 `schema.rs` 中的定义才能正常工作
- ⚠️ 项目统一使用雪花ID（i64）作为主键，不需要数据库自增序列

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
    // 使用 Diesel 查询产品列表的示例（此处省略具体 SQL）
        .fetch_all(pool)
        .await
}
```

### Q6: 如何实现缓存？

**A**: 
在 Service 中通过 `IBaseService::cache()` 或 `self.cache()` 访问缓存：

```rust
impl SysUserService {
    pub async fn get_user_by_id(&self, id: i64) -> Result<Option<SysUser>> {
        // 1. 尝试从缓存获取
        let cache_key = format!("user:{}", id);
        if let Some(cached) = self.cache().get::<SysUser>(&cache_key).await? {
            return Ok(Some(cached));
        }
        
        // 2. 从数据库查询
        let user = self.user_repo.find_by_id(id).await?;
        
        // 3. 写入缓存
        if let Some(ref user) = user {
            self.cache().set(&cache_key, user, Duration::from_secs(3600)).await?;
        }
        
        Ok(user)
    }
}
```

### Q7: 如何使用雪花ID生成器？

**A**: 
```rust
use shared::{next_id, generate_snowflake_id};

// 方式1：生成 i64 类型的ID（推荐）
let id: i64 = next_id()?;

// 方式2：生成 u64 类型的ID
let id: u64 = generate_snowflake_id()?;

// 在Service中使用
pub async fn create_user(&self, cmd: CreateSysUserCommand) -> Result<i64> {
    let id = next_id()?;  // 生成雪花ID
    let user = SysUser { id, ... };
    self.user_repo.save(user).await?;
    Ok(id)
}
```

**注意事项**：
- ✅ 雪花ID生成器在应用启动时自动初始化（通过 `bootstrap()`）
- ✅ 不同服务器实例应配置不同的 `machine_id` 或 `datacenter_id`
- ✅ 配置范围：`machine_id` 和 `datacenter_id` 都是 0-31（5位）
- ✅ 系统会自动合并为 10位机器标识（范围 0-1023）

### Q8: 如何处理文件上传？

**A**: 
1. 使用 `axum::extract::Multipart` 提取文件
2. 使用 `FileUploadService` 保存文件（需要在 infrastructure 层实现）
3. 返回文件路径或URL

### Q9: 如何实现认证？

**A**: 
1. 在 `middleware/auth.rs` 中实现JWT验证
2. 从请求头提取token
3. 验证token有效性
4. 提取用户信息并传递给下一个中间件

**当前状态**：
- ⚠️ `middleware/auth.rs` 当前为**占位实现**（仅透传请求，未实现 JWT 校验）
- ⚠️ **生产环境必须实现 JWT 校验**，否则存在安全风险
- ✅ 后续将继续完善 JWT 验证逻辑

### Q10: 项目使用什么ORM？如何查询数据库？

**A**: 
项目使用 **Diesel ORM**，采用 **Migration First** 模式。

**查询示例**：
```rust
use diesel::prelude::*;
use crate::schema::sys_user;
use crate::models::SysUser;

// 根据ID查询
let user = sys_user::table
    .filter(sys_user::id.eq(user_id))
    .filter(sys_user::is_deleted.eq(false))
    .first::<SysUser>(&mut conn)?;

// 插入
diesel::insert_into(sys_user::table)
    .values(&user)
    .execute(&mut conn)?;

// 更新
diesel::update(sys_user::table.filter(sys_user::id.eq(user_id)))
    .set(sys_user::name.eq("新名称"))
    .execute(&mut conn)?;

// 逻辑删除
diesel::update(sys_user::table.filter(sys_user::id.eq(user_id)))
    .set(sys_user::is_deleted.eq(true))
    .execute(&mut conn)?;
```

**重要提示**：
- ⚠️ 必须先运行迁移创建表，然后才能使用 Diesel 查询
- ⚠️ `schema.rs` 中的 `diesel::table!` 宏只是描述表结构，不用于创建表
- ✅ 使用 `i64` 作为主键类型（雪花ID）
- ✅ 使用逻辑删除（`is_deleted` 字段）而不是物理删除

---

## 快速参考

### 文件位置速查表

| 功能 | 文件位置 | 说明 |
|------|---------|------|
| Diesel模型 | `infrastructure/src/models/{entity}.rs` | 业务模型（Diesel 模型，如 `SysUser`） |
| Diesel Schema | `infrastructure/src/schema.rs` | `diesel::table!` 宏定义表结构 |
| Repository接口 | `infrastructure/src/repository/{entity}/mod.rs` | Repository trait定义（在infrastructure层） |
| Repository实现 | `infrastructure/src/repository/{entity}/repository.rs` | 数据库操作实现（Diesel） |
| Service | `application/src/service/{entity}/service.rs` | 业务流程编排（不使用 trait，直接使用具体结构体） |
| 路由 | `api-host/src/routes/{entity}/handlers.rs` | HTTP路由处理器 |
| 中间件 | `api-host/src/middleware/{name}.rs` | 中间件实现 |
| 工具类 | `infrastructure/src/{tool}.rs` | 技术工具实现 |
| 配置 | `infrastructure/src/config/` | 配置结构定义 |
| 配置文件 | `api-host/config/app.toml` | 实际配置文件 |

### 代码模板

#### Diesel模型模板

```rust
// infrastructure/src/models/{entity}.rs
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::{entity};

#[derive(Debug, Clone, Queryable, Insertable, AsChangeset, Serialize, Deserialize)]
#[diesel(table_name = {entity})]
pub struct {Entity} {
    pub id: i64,  // 雪花ID（i64）
    pub created_user_id: Option<i64>,
    pub created_time: Option<chrono::DateTime<chrono::Utc>>,
    pub version: i64,  // 乐观锁版本号
    pub is_deleted: bool,  // 逻辑删除标记
    pub updated_user_id: Option<i64>,
    pub updated_time: Option<chrono::DateTime<chrono::Utc>>,
    // ... 业务字段
}
```

#### Diesel Schema模板

```rust
// infrastructure/src/schema.rs
diesel::table! {
    {entity} (id) {
        id -> BigInt,
        created_user_id -> Nullable<BigInt>,
        created_time -> Nullable<Timestamptz>,
        version -> BigInt,
        is_deleted -> Bool,
        updated_user_id -> Nullable<BigInt>,
        updated_time -> Nullable<Timestamptz>,
        // ... 业务字段
    }
}
```

#### Repository接口模板

```rust
// infrastructure/src/repository/{entity}/mod.rs
pub mod repository;

use async_trait::async_trait;
use shared::Result;
use crate::models::{Entity};  // 使用 infrastructure 的模型

/// {Entity}Repository trait（定义在 infrastructure 层）
#[async_trait]
pub trait {Entity}Repository: Send + Sync {
    async fn save(&self, entity: {Entity}) -> Result<()>;
    async fn find_by_id(&self, id: i64) -> Result<Option<{Entity}>>;  // 使用 i64（雪花ID）
}

pub use repository::Diesel{Entity}Repository;
```

**重要说明**：
- ✅ Repository trait **定义在 infrastructure 层**，不在 application 层
- ✅ Service 文件中直接使用 `use infrastructure::{Entity}Repository;` 导入 Repository trait
- ✅ 新代码应直接从 `infrastructure` 导入 Repository trait

#### Repository实现模板

```rust
// infrastructure/src/repository/{entity}/repository.rs
use async_trait::async_trait;
use diesel::prelude::*;
use crate::database::DatabasePool;
use crate::models::{Entity};
use crate::schema::{entity};
use super::{Entity}Repository;
use crate::repository::base_repository::{map_db_error, get_write_conn};  // 使用 BaseRepository 工具函数

pub struct Diesel{Entity}Repository {
    pool: Arc<DatabasePool>,
}

impl Diesel{Entity}Repository {
    pub fn new(pool: Arc<DatabasePool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl {Entity}Repository for Diesel{Entity}Repository {
    async fn save(&self, entity: {Entity}) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_write_conn(&pool)?;  // 使用 BaseRepository 工具函数
            diesel::insert_into({entity}::table)
                .values(&entity)
                .execute(&mut conn)
                .map_err(map_db_error)?;  // 使用 BaseRepository 工具函数
            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
```

#### Service模板

```rust
// application/src/service/{entity}/service.rs
use std::sync::Arc;
use shared::{Result, next_id};
use infrastructure::{Entity}Repository;  // 直接从 infrastructure 导入
use infrastructure::models::{Entity};
use super::base_service::{IBaseService, BaseService};

/// 创建{Entity}命令
#[derive(Debug, serde::Deserialize)]
pub struct Create{Entity}Command {
    // ... 字段
}

/// {Entity}服务（不使用 Service trait，但实现 IBaseService）
pub struct {Entity}Service {
    {entity}_repo: Arc<dyn {Entity}Repository>,  // Repository 使用 trait
    base_service: BaseService,  // 组合 BaseService
}

impl {Entity}Service {
    pub fn new({entity}_repo: Arc<dyn {Entity}Repository>) -> Self {
        Self {
            {entity}_repo,
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<CacheService> {
        self.base_service.get_cache()
    }
    
    pub async fn create_{entity}(&self, cmd: Create{Entity}Command) -> Result<i64> {
        // 1. 生成雪花ID
        let id = next_id()?;
        
        // 2. 业务规则验证
        // ...
        
        // 3. 创建实体
        let entity = {Entity} {
            id,
            // ... 其他字段
        };
        
        // 4. 保存
        self.{entity}_repo.save(entity).await?;
        Ok(id)
    }
}

// 实现 IBaseService trait
impl IBaseService for {Entity}Service {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(self.cache())
    }
}
```

#### 路由模板

**完整的路由模块模板（包含 OpenAPI 注解和 State 注入）：**

```rust
// api-host/src/routes/{entity}/handlers.rs
use axum::{
    Router,
    routing::{get, post, put, delete},
    Json,
    extract::{Path, State, Query},
};
use shared::{ApiResult, Result};
use application::{Create{Entity}Command, Update{Entity}Command};
use crate::state::AppState;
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
    State(state): State<AppState>,
    Json(cmd): Json<Create{Entity}Command>,
) -> Json<ApiResult<i64>> {
    match state.{entity}_service.create_{entity}(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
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
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<serde_json::Value>> {
    match state.{entity}_service.get_{entity}_by_id(id).await {
        Ok(Some(entity)) => Json(ApiResult::success(serde_json::json!(entity))),
        Ok(None) => Json(ApiResult::error(404, format!("{Entity} {} 不存在", id))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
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
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(cmd): Json<Update{Entity}Command>,
) -> Json<ApiResult<()>> {
    match state.{entity}_service.update_{entity}(id, cmd).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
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
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Json<ApiResult<()>> {
    match state.{entity}_service.delete_{entity}(id).await {
        Ok(_) => Json(ApiResult::success(())),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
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
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> Json<ApiResult<serde_json::Value>> {
    let page = params.page.unwrap_or(1);
    let page_size = params.page_size.unwrap_or(10);
    match state.{entity}_service.find_page(Pagination { page, page_size }).await {
        Ok(result) => Json(ApiResult::success(serde_json::json!(result))),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}

/// 注册{Entity}路由
pub fn routes() -> Router<AppState> {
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
diesel migration run

# 回滚迁移
diesel migration revert
```

### 依赖注入完整示例

**在api-host/src/app.rs中**：

```rust
use crate::state::AppState;

pub async fn create_app(swagger_config: &SwaggerConfig) -> Result<Router<AppState>> {
    // 1. 创建应用状态（包含所有服务实例）
    let state = AppState::new();
    
    // 2. 创建路由并注入状态
    let app = Router::new()
        .merge(routes::sys_user::routes())
        .merge(routes::sys_role::routes())
        .with_state(state);  // 注入状态
    
    Ok(app)
}
```

**在路由中使用State**：

```rust
use axum::extract::State;
use crate::state::AppState;

async fn create_user(
    State(state): State<AppState>,  // 提取状态
    Json(cmd): Json<CreateSysUserCommand>,
) -> Json<ApiResult<i64>> {
    match state.user_service.create_user(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}
```

**AppState 定义（api-host/src/state.rs）**：

```rust
#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<SysUserService>,
    pub role_service: Arc<SysRoleService>,
}

impl AppState {
    pub fn new() -> Self {
        // 初始化所有服务实例
        // ...
    }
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
1. 定义Diesel模型和Schema（infrastructure）
2. 定义Repository接口（infrastructure）
3. 实现Repository（infrastructure，使用BaseRepository工具函数）
4. 实现Service（application，实现IBaseService并组合BaseService）
5. 在AppState中添加新服务（api-host/src/state.rs）
6. 定义路由（api-host，使用State<AppState>注入服务）
7. 在openapi.rs中注册路径
8. 创建数据库迁移（migrations）

遵循这个流程，可以高效、规范地开发新功能。

**下一步**：
- 阅读 [ARCHITECTURE_ANALYSIS(架构分析与依赖关系).md](./ARCHITECTURE_ANALYSIS(架构分析与依赖关系).md) 了解架构设计
- 阅读 [README.md](../README.md) 了解项目概述
- 查看示例代码：`infrastructure/src/models/sys_user.rs`、`application/src/service/sys_user/service.rs`、`api-host/src/routes/sys_user/handlers.rs`
