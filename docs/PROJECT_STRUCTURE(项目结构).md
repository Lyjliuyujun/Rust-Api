# Rust-Api 项目结构梳理文档

本文档详细梳理了Rust-Api项目的结构，帮助开发者快速理解各模块的功能和关系。

> **相关文档**：
> - [架构分析文档](ARCHITECTURE_ANALYSIS(架构分析与依赖关系).md) - 详细的依赖关系和作用关系分析
> - [开发指南](DEVELOPMENT_GUIDE(开发指导).md) - 完整的开发流程和最佳实践

---

## 项目整体结构

```
Rust-Api/
├── Cargo.toml                    # 工作空间配置
├── README.md                     # 项目说明
├── DEVELOPMENT_GUIDE(开发指导).md          # 开发指导文档（本文档的补充）
├── PROJECT_STRUCTURE.md          # 项目结构梳理（本文档）
├── ARCHITECTURE_ANALYSIS.md      # 架构分析与依赖关系（详细分析）
│
├── shared/                       # 共享模块
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs               # 模块导出
│       ├── error.rs             # 错误类型定义
│       ├── types.rs             # 共享类型（EntityId、Pagination等）
│       ├── result.rs            # API响应格式
│       ├── crypto.rs            # 密码服务接口定义
│       ├── snowflake.rs         # 雪花ID生成器
│       └── cache.rs             # 缓存服务接口定义
│
├── application/                  # 应用服务层
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs               # 模块导出，导出 Service 和 Command 类型
│       └── service/             # 服务实现（不使用 trait，直接使用具体结构体，从 infrastructure 导入 Repository trait）
│           ├── mod.rs           # 服务模块导出
│           ├── base_service.rs  # 基础服务接口和实现
│           ├── sys_user/        # 系统用户服务
│           │   ├── mod.rs
│           │   └── service.rs
│           └── sys_role/        # 系统角色服务
│               ├── mod.rs
│               └── service.rs
│
├── infrastructure/              # 基础设施层
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs               # 模块导出
│       ├── config.rs            # 配置管理
│       ├── logging.rs           # 日志初始化
│       ├── database.rs          # 数据库连接池
│       ├── cache.rs             # 缓存服务
│       ├── crypto.rs            # 密码服务实现
│       ├── http_client.rs       # HTTP客户端
│       ├── schema.rs            # Diesel schema定义
│       ├── models/               # 业务模型（Diesel 模型）
│       │   ├── mod.rs
│       │   ├── sys_user.rs      # 系统用户模型
│       │   └── sys_role.rs      # 系统角色模型
│       └── repository/          # Repository实现
│           ├── mod.rs
│           ├── sys_user/        # 用户Repository
│           │   ├── mod.rs
│           │   └── repository.rs
│           └── sys_role/        # 角色Repository
│               ├── mod.rs
│               └── repository.rs
│
├── api-host/                    # API入口
│   ├── Cargo.toml
│   ├── config/
│   │   └── app.toml             # 应用配置文件
│   └── src/
│       ├── main.rs              # 程序入口
│       ├── bootstrap.rs         # 应用启动引导（初始化日志、配置、数据库、缓存、雪花ID）
│       ├── server.rs            # HTTP服务器启动模块
│       ├── app.rs               # 应用组装（路由和中间件）
│       ├── openapi.rs           # OpenAPI文档定义
│       ├── macros.rs            # 路由宏定义（简化OpenAPI注解）
│       ├── routes/              # 路由模块
│       │   ├── mod.rs
│       │   ├── sys_user/        # 系统用户路由
│       │   │   ├── mod.rs
│       │   │   └── handlers.rs
│       │   ├── sys_role/        # 系统角色路由
│       │   │   ├── mod.rs
│       │   │   └── handlers.rs
│       │   └── MACROS_EXAMPLES(路由宏使用示例).md  # 宏使用示例文档
│       └── middleware/          # 中间件模块
│           ├── mod.rs
│           └── auth.rs          # 认证中间件
│
└── migrations/                  # 数据库迁移
    ├── README.md                # 迁移说明
    ├── 20250101000000_create_sys_user_table/  # 系统用户表迁移
    │   ├── up.sql               # 创建表SQL
    │   └── down.sql             # 回滚SQL
    └── 20250101000001_create_sys_role_table/  # 系统角色表迁移
        ├── up.sql               # 创建表SQL
        └── down.sql             # 回滚SQL
```

---

## 各模块详细说明

### 1. shared（共享模块）

**路径**：`shared/`

**职责**：定义共享的类型、接口、错误处理、响应格式

**依赖关系**：
- 依赖：无（只依赖标准库和基础工具库）
- 被依赖：所有其他模块

**核心文件**：

| 文件 | 说明 | 关键内容 |
|------|------|---------|
| `error.rs` | 错误类型定义 | `AppError` 枚举，统一错误处理 |
| `types.rs` | 共享类型 | `EntityId`、`Pagination`、`PaginatedResponse` 等 |
| `result.rs` | API响应格式 | `ApiResult<T>` 统一响应结构 |
| `crypto.rs` | 密码服务接口 | `PasswordService` trait |
| `snowflake.rs` | 雪花ID生成器 | `init_snowflake_generator()`、`generate_snowflake_id()`、`next_id()` |
| `cache.rs` | 缓存服务接口 | `CacheService` trait |

**关键设计**：
- ✅ 定义接口（trait），不实现具体逻辑
- ✅ 可以被所有模块依赖
- ✅ 提供统一的错误处理和响应格式

---

---

### 3. application（应用服务层）

**路径**：`application/`

**职责**：实现业务流程编排，协调领域模型和基础设施

**依赖关系**：
- 依赖：`shared`、`infrastructure`（使用 Repository trait 和 models）
- 被依赖：`api-host`
- **重要说明**：application 依赖 infrastructure 来使用 Repository trait 和业务模型

**核心文件**：

| 文件 | 说明 | 关键内容 |
|------|------|---------|
| `lib.rs` | 模块导出 | 导出 Service 和 Command 类型 |
| `service/base_service.rs` | 基础服务接口 | `IBaseService` trait、`BaseService`、`BaseServiceSystem`（当前未使用） |
| `service/sys_user/service.rs` | 系统用户服务 | `SysUserService`，用户创建、查询、更新、删除（不使用 trait） |
| `service/sys_role/service.rs` | 系统角色服务 | `SysRoleService`，角色创建、查询、更新、删除（不使用 trait） |

**重要说明**：
- ⚠️ **Repository trait 定义在 infrastructure 层**，Service 文件中直接使用 `use infrastructure::{Entity}Repository;` 导入
- ⚠️ **Service 不使用 trait**：当前项目中各实体的 Service 采用独立实现方式，不使用 trait
- ✅ 新代码应直接从 `infrastructure` 导入 Repository trait

**关键设计**：
- ✅ 负责业务流程编排和事务管理
- ✅ 通过依赖注入获取Repository和工具服务
- ✅ 所有方法都是异步的
- ⚠️ **Repository trait 定义在 infrastructure 层**，Service 文件中直接使用 `use infrastructure::{Entity}Repository;` 导入
- ⚠️ **Service 不使用 trait**：当前项目中各实体的 Service 采用独立实现方式，不使用 trait

**示例**：
```rust
// application/src/service/sys_user/service.rs
pub struct SysUserService {
    user_repo: Arc<dyn SysUserRepository>,
    password_service: Arc<dyn PasswordService>,
}

impl SysUserService {
    pub fn new(
        user_repo: Arc<dyn SysUserRepository>,
        password_service: Arc<dyn PasswordService>,
    ) -> Self {
        Self { user_repo, password_service }
    }
    
    pub async fn create_user(&self, cmd: CreateSysUserCommand) -> Result<i64> {
        // 1. 生成雪花ID
        // 2. 密码加密
        // 3. 调用Repository保存
    }
}
```

---

### 4. infrastructure（基础设施层）

**路径**：`infrastructure/`

**职责**：提供技术基础设施的具体实现

**依赖关系**：
- 依赖：`shared`
- 被依赖：`api-host`、`application`（application 使用 infrastructure 的 Repository trait 和模型）

**核心文件**：

| 文件 | 说明 | 关键内容 |
|------|------|---------|
| `config/` | 配置管理模块 | `AppConfig`、`DatabaseConfig`、`RedisConfig`、`ServerConfig`、`SwaggerConfig`、`SnowflakeConfig` |
| `logging.rs` | 日志初始化 | `init_logging()`，日志系统初始化 |
| `database.rs` | 数据库连接池 | `DatabasePool`、`PgPool`，支持读写分离（Diesel） |
| `cache.rs` | 缓存服务 | `CacheService`，多级缓存（本地+Redis） |
| `crypto.rs` | 密码服务实现 | `Argon2PasswordService`，密码哈希和验证 |
| `http_client.rs` | HTTP客户端 | `HttpClient`，外部HTTP请求封装 |
| `schema.rs` | Diesel schema | `diesel::table!` 宏定义表结构 |
| `models/` | 业务模型 | `SysUser`、`SysRole` 等 Diesel 模型 |
| `repository/sys_user/mod.rs` | 用户Repository接口 | `SysUserRepository` trait **定义** |
| `repository/sys_user/repository.rs` | 用户Repository实现 | `DieselSysUserRepository`（实现 `SysUserRepository` trait） |
| `repository/sys_role/mod.rs` | 角色Repository接口 | `SysRoleRepository` trait **定义** |
| `repository/sys_role/repository.rs` | 角色Repository实现 | `DieselSysRoleRepository`（实现 `SysRoleRepository` trait） |

**重要说明**：
- ✅ **Repository trait 定义在 infrastructure 层**（如 `repository/sys_user/mod.rs`）
- ✅ Repository 实现也在 infrastructure 层（如 `repository/sys_user/repository.rs`）
- ✅ Service 文件中直接使用 `use infrastructure::{Entity}Repository;` 导入 Repository trait

**关键设计**：
- ✅ **定义 Repository trait**：Repository trait 定义在 infrastructure 层
- ✅ **实现 Repository trait**：提供 Repository 的具体实现
- ✅ 实现 shared 模块定义的接口（如 `PasswordService`、`CacheService`）
- ✅ 包含所有技术细节（数据库操作、缓存操作等）
- ✅ 不包含业务逻辑

**示例**：
```rust
// infrastructure/src/repository/sys_user/repository.rs
#[async_trait]
impl SysUserRepository for DieselSysUserRepository {
    async fn save(&self, user: SysUser) -> Result<()> {
        // 使用 Diesel 进行数据库操作
    }
}
```

---

### 5. api-host（API入口）

**路径**：`api-host/`

**职责**：HTTP服务入口，路由定义，中间件

**依赖关系**：
- 依赖：所有其他模块
- 被依赖：无（最顶层）

**核心文件**：

| 文件 | 说明 | 关键内容 |
|------|------|---------|
| `main.rs` | 程序入口 | 调用 `bootstrap()` 初始化，调用 `create_app()` 创建路由，调用 `start_server()` 启动服务器 |
| `bootstrap.rs` | 应用启动引导 | `bootstrap()`，按顺序初始化：日志 → 配置 → 数据库 → 缓存 → 雪花ID |
| `server.rs` | HTTP服务器启动 | `start_server()`，启动 Axum HTTP 服务器，支持自动打开 Swagger UI |
| `app.rs` | 应用组装 | `create_app()`，组装路由和中间件，根据配置决定是否启用 Swagger UI |
| `openapi.rs` | OpenAPI文档 | `ApiDoc`，聚合所有 API 路径，生成 Swagger UI 文档 |
| `macros.rs` | 路由宏定义 | 简化 OpenAPI 注解的宏（`api_get!`、`api_post!` 等） |
| `routes/sys_user/handlers.rs` | 系统用户路由处理器 | `/api/sys/users` 相关端点（CRUD操作） |
| `routes/sys_role/handlers.rs` | 系统角色路由处理器 | `/api/sys/roles` 相关端点（CRUD操作） |
| `middleware/auth.rs` | 认证中间件 | JWT验证中间件 |

**关键设计**：
- ✅ 定义HTTP路由和处理器
- ✅ 应用中间件（认证、日志等）
- ✅ 处理HTTP请求和响应
- ✅ 路由处理器通过 `State<AppState>` 注入服务实例（避免重复创建，提升性能）

**启动流程**：
```rust
// api-host/src/main.rs
#[tokio::main]
async fn main() -> Result<()> {
    // 1. 初始化应用（日志、配置、数据库、缓存、雪花ID）
    let config = bootstrap().await?;
    
    // 2. 创建应用路由
    let app = create_app(&config.swagger).await?;
    
    // 3. 启动HTTP服务器
    start_server(app, &config).await?;
    
    Ok(())
}
```

**路由处理器示例**：
```rust
// api-host/src/routes/sys_user/handlers.rs
use axum::extract::State;
use crate::state::AppState;

pub async fn create_user(
    State(state): State<AppState>,  // 通过 State 注入服务
    Json(cmd): Json<CreateSysUserCommand>,
) -> Json<ApiResult<i64>> {
    // 使用注入的服务实例
    match state.user_service.create_user(cmd).await {
        Ok(id) => Json(ApiResult::success(id)),
        Err(e) => Json(ApiResult::from_error(&e)),
    }
}
```

---

## 模块间依赖关系图

```
┌─────────────┐
│   api-host  │  (最顶层，组装所有模块)
└──────┬──────┘
       │
       ├─────────────────┬─────────────────┐
       │                 │                 │
┌──────▼──────┐   ┌──────▼──────┐   ┌──────▼──────────┐
│ application │   │infrastructure│   │    shared      │
│  (服务层)   │   │  (基础设施)  │   │   (共享接口)   │
└──────┬──────┘   └──────┬──────┘   └──────┬──────────┘
       │                 │                 │
       └─────────────────┼─────────────────┘
                         │
                  ┌──────▼──────┐
                  │ infrastructure │
                  │  (业务模型)   │
                  │  (Diesel模型) │
                  └─────────────┘
```

### 依赖规则

1. **shared** → 无业务依赖（只依赖标准库和基础工具库）
2. **application** → `shared`、`infrastructure`（使用 Repository trait 和 models）
3. **infrastructure** → `shared`（定义 Repository trait 和实现，提供技术基础设施）
4. **api-host** → 所有模块（负责组装）

### 为什么这样设计？

- ✅ **避免循环依赖**：application和infrastructure不互相依赖
- ✅ **依赖倒置**：Repository trait定义在infrastructure层，通过trait实现了解耦
- ✅ **清晰边界**：每层职责明确，易于维护
- ✅ **共享模块独立**：shared模块不依赖业务模块，只提供基础类型和接口

---

## 数据流向

### 请求处理流程

```
HTTP请求
  ↓
api-host/routes (路由层)
  ↓
api-host/middleware (中间件层)
  ↓
application/{entity}_service (服务层)
  ↓
application/service/{entity}/service.rs (服务层，业务规则验证和流程编排)
  ↓
infrastructure/repository_impl (数据访问层)
  ↓
数据库/缓存
```

### 应用启动流程

```
main.rs
  ↓
bootstrap() - 应用启动引导
  ├─ init_logging() - 初始化日志
  ├─ load_config() - 加载配置
  ├─ init_database_pool() - 初始化数据库连接池
  ├─ init_cache_service() - 初始化缓存服务
  └─ init_snowflake_generator() - 初始化雪花ID生成器
  ↓
create_app() - 创建应用路由
  ├─ 创建 AppState（包含所有服务实例）
  ├─ 合并路由（sys_user、sys_role）
  ├─ 应用中间件（TraceLayer、CorsLayer、auth）
  ├─ 注入 State（with_state(state)）
  └─ 根据配置决定是否启用 Swagger UI
  ↓
start_server() - 启动HTTP服务器
  ├─ 绑定地址和端口
  ├─ 可选：自动打开 Swagger UI
  └─ 启动 Axum 服务器
```

### 请求处理流程

```
HTTP请求
  ↓
api-host/routes (路由层)
  ├─ 通过 State<AppState> 提取服务实例（避免重复创建）
  └─ 调用服务方法
  ↓
api-host/middleware (中间件层)
  ├─ auth 中间件（⚠️ 当前为透传，生产环境需实现 JWT 校验）
  └─ 其他中间件（日志、CORS 等）
  ↓
application/service (服务层)
  ├─ 业务逻辑编排
  ├─ 调用Repository（通过 trait 或具体类型）
  ├─ 使用工具服务（密码加密、雪花ID生成等）
  └─ 使用缓存服务（通过 IBaseService::cache()）
  ↓
infrastructure/repository (数据访问层)
  ├─ 使用 BaseRepository 工具函数（get_write_conn、get_read_conn、map_db_error）
  ├─ 使用 Diesel 进行数据库操作
  └─ 返回结果
  ↓
返回响应
```

---

## 关键设计模式

### 1. Repository模式

**定义**：Repository trait 定义在 infrastructure 层，实现在 infrastructure 层

**优点**：
- 解耦业务逻辑和数据访问
- 便于测试（可以mock Repository）
- 支持多种数据源（数据库、缓存、文件等）
- 使用 BaseRepository 工具函数，减少重复代码

**示例**：
```rust
// infrastructure/src/repository/sys_user/mod.rs (trait定义)
#[async_trait]
pub trait SysUserRepository: Send + Sync {
    async fn save(&self, user: SysUser) -> Result<()>;
}

// infrastructure/src/repository/sys_user/repository.rs (具体实现)
use crate::repository::base_repository::{map_db_error, get_write_conn};  // 使用 BaseRepository 工具函数

#[async_trait]
impl SysUserRepository for DieselSysUserRepository {
    async fn save(&self, user: SysUser) -> Result<()> {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = get_write_conn(&pool)?;  // 使用 BaseRepository 工具函数
            diesel::insert_into(sys_user::table)
                .values(&user)
                .execute(&mut conn)
                .map_err(map_db_error)?;  // 使用 BaseRepository 工具函数
            Ok(())
        })
        .await
        .map_err(|e| map_db_error(e))?
    }
}
```

### 2. State 注入模式（当前使用）

**定义**：在应用启动时创建 `AppState`（包含所有服务实例），通过 `State<AppState>` 注入到所有路由处理器

**设计考虑**：
- 服务实例在应用启动时创建一次（在 `app.rs` 的 `create_app()` 中），通过 `with_state()` 注入到 Router
- 路由处理器通过 `State<AppState>` 提取器获取服务实例，避免每个请求都重复创建服务
- 提升性能，适合高 QPS 场景
- 服务仍然通过构造函数接收依赖，保持可测试性
- 符合 Axum 框架的最佳实践

**示例**：
```rust
// ✅ 服务定义：通过构造函数接收依赖
pub struct UserService {
    user_repo: Arc<dyn UserRepository>,
}

impl UserService {
    pub fn new(user_repo: Arc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }
}

// ✅ 路由处理器：使用 State 注入服务实例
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

### 3. BaseService / IBaseService 模式

**定义**：所有 Service 都实现 `IBaseService` trait 并组合 `BaseService`，提供统一的通用能力（如缓存访问）

**优点**：
- 统一的通用能力访问接口
- 易于扩展（未来可添加日志、监控等）
- 类型安全，通过 trait 确保所有服务都提供通用能力

**示例**：
```rust
// application/src/service/sys_user/service.rs
use super::base_service::{IBaseService, BaseService};

pub struct SysUserService {
    user_repo: Arc<dyn SysUserRepository>,
    password_service: Arc<dyn PasswordService>,
    base_service: BaseService,  // 组合 BaseService
}

impl SysUserService {
    pub fn new(...) -> Self {
        Self {
            // ...
            base_service: BaseService::new(),
        }
    }
    
    /// 获取缓存服务（便捷方法）
    pub fn cache(&self) -> Arc<CacheService> {
        self.base_service.get_cache()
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

## 文件命名规范

### 业务模型（Diesel 模型）
- 文件名：`models/{entity}.rs`（在 infrastructure 中）
- 结构体名：`{Entity}`（首字母大写）
- 示例：`models/sys_user.rs` → `SysUser`

### Repository
- 接口：`{Entity}Repository` trait（在infrastructure/src/repository/{entity}/mod.rs中定义）
- 实现：`Diesel{Entity}Repository`（在infrastructure/src/repository/{entity}/repository.rs中）
- 示例：`SysUserRepository`（定义在infrastructure层）、`DieselSysUserRepository`

### Service
- 目录结构：`service/{entity}/service.rs`
- 结构体名：`{Entity}Service`
- 示例：`service/sys_user/service.rs` → `SysUserService`

### 路由
- 目录结构：`routes/{entity}/handlers.rs`
- 函数名：`{action}_{entity}`
- 示例：`routes/sys_user/handlers.rs` → `create_user`、`get_user`

### 中间件
- 文件名：`{name}.rs`
- 函数名：`{name}_middleware`
- 示例：`auth.rs` → `auth_middleware`

---

## 总结

本文档梳理了Rust-Api项目的完整结构，包括：

1. ✅ **4个核心模块**：shared、application、infrastructure、api-host
2. ✅ **清晰的职责划分**：每层职责单一，边界清晰
3. ✅ **依赖关系**：避免循环依赖，依赖倒置
4. ✅ **设计模式**：Repository模式、State注入模式、BaseService/IBaseService模式
5. ✅ **核心特性**：
   - 雪花ID生成器（统一使用 i64 作为实体ID）
   - Diesel ORM（Migration First 模式）
   - 多级缓存（本地缓存 + Redis）
   - 完整的审计字段支持（创建人、创建时间、更新人、更新时间）
   - 乐观锁版本号
   - 逻辑删除

**关键模块说明**：
- **bootstrap.rs**：应用启动引导，按顺序初始化所有基础设施组件
- **server.rs**：HTTP服务器启动，支持自动打开 Swagger UI
- **snowflake.rs**：雪花ID生成器，基于 ferroid 库实现
- **BaseService / IBaseService**：基础服务接口和实现，所有 Service 都实现 `IBaseService` trait 并组合 `BaseService`，提供统一的缓存等通用能力
- **BaseRepository**：基础仓储工具函数，所有 Repository 都使用其提供的 `get_write_conn`、`get_read_conn`、`map_db_error` 等工具函数
- **AppState**：应用状态管理，包含所有服务实例，通过 `State<AppState>` 注入到路由处理器

**下一步**：
- 阅读 [DEVELOPMENT_GUIDE(开发指导).md](./DEVELOPMENT_GUIDE(开发指导).md) 学习如何开发新功能
- 阅读 [QUICKSTART(快速启动指南).md](./QUICKSTART(快速启动指南).md) 了解如何启动项目
- 查看示例代码理解实际实现
