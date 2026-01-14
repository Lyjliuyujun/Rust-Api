# 项目架构分析与依赖关系文档

本文档详细分析 Rust-Api 项目的文件结构、各 crate 之间的依赖关系和作用关系。

---

## 项目整体结构

```
Rust-Api/
├── Cargo.toml                    # 工作空间配置文件
├── Cargo.lock                    # 依赖锁定文件
│
├── shared/                       # 共享模块（最底层）
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs               # 模块导出
│       ├── error.rs             # 统一错误类型
│       ├── types.rs             # 共享类型定义
│       ├── result.rs            # API响应格式
│       └── crypto.rs            # 密码服务接口定义
│
├── domain/                       # 领域模型层
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs               # 模块导出
│       ├── user.rs              # 用户领域模型
│       ├── order.rs             # 订单领域模型
│       └── events.rs            # 领域事件定义
│
├── application/                  # 应用服务层
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs               # 模块导出
│       ├── repository.rs        # Repository接口定义
│       ├── user_service.rs      # 用户服务
│       └── order_service.rs     # 订单服务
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
│       └── repository_impl.rs   # Repository具体实现
│
├── api-host/                    # API入口（最顶层）
│   ├── Cargo.toml
│   ├── config/
│   │   └── app.toml             # 应用配置文件
│   └── src/
│       ├── main.rs              # 程序入口
│       ├── app.rs               # 应用组装
│       ├── openapi.rs           # OpenAPI文档定义
│       ├── macros.rs            # 路由宏定义
│       ├── routes/              # 路由模块
│       │   ├── mod.rs
│       │   ├── health.rs        # 健康检查路由
│       │   ├── user.rs          # 用户路由
│       │   ├── order.rs          # 订单路由
│       │   └── user_example.rs  # 示例文件（可删除）
│       └── middleware/          # 中间件模块
│           ├── mod.rs
│           └── auth.rs          # 认证中间件
│
└── migrations/                  # 数据库迁移
    └── README.md
```

---

## 各 Crate 详细分析

### 1. shared（共享模块）

**路径**：`shared/`

**职责**：定义共享的类型、接口、错误处理、响应格式

**依赖关系**：
- **依赖**：仅标准库和基础工具库
  - `serde`, `serde_json` - 序列化
  - `thiserror` - 错误处理
  - `anyhow` - 错误处理
  - `uuid` - UUID类型
  - `chrono` - 时间类型
  - `sqlx` - 数据库类型（仅类型，不实现）
  - `redis` - Redis类型（仅类型，不实现）
  - `async-trait` - 异步trait支持
- **被依赖**：所有其他模块

**核心文件**：

| 文件 | 导出内容 | 说明 |
|------|---------|------|
| `error.rs` | `AppError`, `Result<T>` | 统一错误类型和结果类型 |
| `types.rs` | `UserId`, `OrderId`, `Pagination`, `PaginatedResponse` | 共享类型别名和结构 |
| `result.rs` | `ApiResult<T>` | API统一响应格式 |
| `crypto.rs` | `PasswordService` trait | 密码服务接口定义 |

**关键设计**：
- ✅ 不依赖任何业务模块（domain、application等）
- ✅ 只定义接口（trait）和类型，不实现具体逻辑
- ✅ 可以被所有模块安全依赖

---

### 2. domain（领域模型层）

**路径**：`domain/`

**职责**：定义业务领域模型和领域规则

**依赖关系**：
- **依赖**：
  - `shared` - 使用共享类型和错误处理
  - `serde` - 序列化支持
  - `uuid` - UUID类型
  - `chrono` - 时间类型
- **被依赖**：
  - `application` - 使用领域模型
  - `infrastructure` - Repository实现需要领域模型

**核心文件**：

| 文件 | 导出内容 | 说明 |
|------|---------|------|
| `user.rs` | `User` | 用户领域模型 |
| `order.rs` | `Order`, `OrderStatus`, `OrderItem` | 订单领域模型和状态枚举 |
| `events.rs` | `DomainEvent` | 领域事件定义 |

**关键设计**：
- ✅ 包含业务规则和领域逻辑
- ✅ 不依赖基础设施（数据库、缓存等）
- ✅ 实体方法应该是纯函数，不包含副作用
- ✅ 状态流转规则在实体内部定义

**示例依赖**：
```rust
// domain/src/user.rs
use shared::UserId;  // 使用共享类型

// domain/src/order.rs
use shared::{OrderId, Result, AppError};  // 使用共享类型和错误处理
```

---

### 3. application（应用服务层）

**路径**：`application/`

**职责**：实现业务流程编排，协调领域模型和基础设施

**依赖关系**：
- **依赖**：
  - `shared` - 使用类型、错误处理、接口
  - `domain` - 使用领域模型
  - `tokio` - 异步运行时
  - `async-trait` - 异步trait支持
  - `serde` - 序列化
  - `anyhow` - 错误处理
  - `uuid` - UUID类型
  - `sqlx` - 数据库类型（仅类型，不实现）
- **被依赖**：
  - `api-host` - 使用服务层
  - `infrastructure` - Repository实现需要Repository trait
- **不依赖**：`infrastructure`（避免循环依赖）

**核心文件**：

| 文件 | 导出内容 | 说明 |
|------|---------|------|
| `repository.rs` | `UserRepository`, `OrderRepository` trait | Repository接口定义 |
| `user_service.rs` | `UserService`, `CreateUserCommand` | 用户服务和命令 |
| `order_service.rs` | `OrderService`, `CreateOrderCommand` | 订单服务和命令 |

**关键设计**：
- ✅ 不包含核心业务规则（规则在domain层）
- ✅ 负责流程编排和事务管理
- ✅ 通过依赖注入获取Repository和工具服务
- ✅ 所有方法都是异步的（async fn）

**示例依赖**：
```rust
// application/src/repository.rs
use shared::{Result, UserId, OrderId};  // 使用共享类型
use domain::{User, Order};              // 使用领域模型

// application/src/user_service.rs
use shared::{Result, UserId, PasswordService};  // 使用共享接口
use domain::User;                                // 使用领域模型
use super::repository::UserRepository;          // 使用Repository接口
```

---

### 4. infrastructure（基础设施层）

**路径**：`infrastructure/`

**职责**：提供技术基础设施的具体实现

**依赖关系**：
- **依赖**：
  - `shared` - 使用类型、错误处理、接口
  - `domain` - Repository实现需要领域模型
  - `application` - Repository实现需要Repository trait
  - `tokio` - 异步运行时
  - `serde`, `serde_json` - 序列化
  - `anyhow`, `thiserror` - 错误处理
  - `tracing`, `tracing-subscriber` - 日志
  - `config` - 配置管理
  - `sqlx`, `sea-orm` - 数据库操作
  - `redis`, `moka` - 缓存
  - `reqwest` - HTTP客户端
  - `async-trait` - 异步trait支持
  - `chrono`, `uuid` - 工具类型
  - `argon2` - 密码加密
- **被依赖**：
  - `api-host` - 使用基础设施服务

**核心文件**：

| 文件 | 导出内容 | 说明 |
|------|---------|------|
| `config.rs` | `AppConfig`, `load_config()` | 配置管理和加载 |
| `logging.rs` | `init_logging()` | 日志系统初始化 |
| `database.rs` | `DatabasePool`, `init_database_pool()` | 数据库连接池 |
| `cache.rs` | `CacheService`, `init_cache_service()` | 多级缓存服务 |
| `crypto.rs` | `Argon2PasswordService` | 密码服务实现 |
| `http_client.rs` | `HttpClient` | HTTP客户端封装 |
| `repository_impl.rs` | `SqlxUserRepository`, `SqlxOrderRepository` | Repository具体实现 |

**关键设计**：
- ✅ 实现shared和application模块定义的接口
- ✅ 包含所有技术细节（数据库操作、缓存操作等）
- ✅ 不包含业务逻辑

**示例依赖**：
```rust
// infrastructure/src/repository_impl.rs
use shared::{Result, UserId, OrderId};           // 使用共享类型
use domain::{User, Order};                       // 使用领域模型
use application::repository::{UserRepository, OrderRepository};  // 实现Repository接口

// infrastructure/src/crypto.rs
use shared::{Result, PasswordService as PasswordServiceTrait};  // 实现共享接口
```

---

### 5. api-host（API入口）

**路径**：`api-host/`

**职责**：HTTP服务入口，路由定义，中间件

**依赖关系**：
- **依赖**：
  - `shared` - 使用类型、错误处理、响应格式
  - `domain` - 使用领域模型（可选）
  - `application` - 使用服务层
  - `infrastructure` - 使用基础设施服务
  - `tokio` - 异步运行时
  - `axum`, `tower`, `tower-http` - Web框架
  - `serde`, `serde_json` - 序列化
  - `anyhow` - 错误处理
  - `tracing` - 日志
  - `utoipa`, `utoipa-swagger-ui` - OpenAPI文档
  - `uuid` - UUID类型
- **被依赖**：无（最顶层）

**核心文件**：

| 文件 | 说明 |
|------|------|
| `main.rs` | 程序入口，初始化日志、数据库、缓存，启动服务器 |
| `app.rs` | 应用组装，创建路由和中间件 |
| `openapi.rs` | OpenAPI文档定义，聚合所有API路径 |
| `macros.rs` | 路由宏定义，简化OpenAPI注解 |
| `routes/health.rs` | 健康检查路由 |
| `routes/user.rs` | 用户相关路由 |
| `routes/order.rs` | 订单相关路由 |
| `middleware/auth.rs` | 认证中间件 |

**关键设计**：
- ✅ 组装所有依赖（Repository、Service等）
- ✅ 定义HTTP路由和处理器
- ✅ 应用中间件（认证、日志等）
- ✅ 处理HTTP请求和响应

**示例依赖**：
```rust
// api-host/src/main.rs
use infrastructure::{load_config, init_logging, init_database_pool, init_cache_service};
use app::create_app;

// api-host/src/app.rs
use infrastructure::config::SwaggerConfig;
use crate::routes;
use crate::openapi::ApiDoc;

// api-host/src/routes/user.rs
use shared::ApiResult;
use application::{UserService, CreateUserCommand};
```

---

## 依赖关系图

### 层次结构

```
┌─────────────────────────────────────┐
│         api-host (最顶层)            │
│  - HTTP服务、路由、中间件            │
└──────────────┬──────────────────────┘
               │
       ┌───────┴───────┬───────────────┐
       │               │               │
┌──────▼──────┐  ┌─────▼──────┐  ┌────▼──────────┐
│ application │  │infrastructure│  │    shared     │
│  (服务层)   │  │  (基础设施)  │  │   (共享接口)  │
└──────┬──────┘  └─────┬──────┘  └────┬──────────┘
       │               │               │
       └───────────────┼───────────────┘
                       │
                  ┌────▼──────┐
                  │  domain   │
                  │ (领域模型) │
                  └───────────┘
```

### 详细依赖关系

```
api-host
  ├── application
  │     ├── shared
  │     └── domain
  │           └── shared
  ├── infrastructure
  │     ├── shared
  │     ├── domain
  │     │     └── shared
  │     └── application
  │           ├── shared
  │           └── domain
  └── shared

domain
  └── shared

application
  ├── shared
  └── domain
        └── shared

infrastructure
  ├── shared
  ├── domain
  │     └── shared
  └── application
        ├── shared
        └── domain
              └── shared
```

---

## 依赖规则总结

### 1. 依赖方向规则

| 模块 | 可以依赖 | 不能依赖 |
|------|---------|---------|
| `shared` | 仅标准库和基础工具库 | 任何业务模块 |
| `domain` | `shared` | `application`, `infrastructure`, `api-host` |
| `application` | `shared`, `domain` | `infrastructure`, `api-host` |
| `infrastructure` | `shared`, `domain`, `application` | `api-host` |
| `api-host` | 所有模块 | 无 |

### 2. 接口定义位置

| 接口类型 | 定义位置 | 实现位置 |
|---------|---------|---------|
| Repository trait | `application/src/repository.rs` | `infrastructure/src/repository_impl.rs` |
| PasswordService trait | `shared/src/crypto.rs` | `infrastructure/src/crypto.rs` |

### 3. 依赖注入模式

- **Service层**：通过构造函数注入Repository和工具服务
- **Repository实现**：通过构造函数注入数据库连接池
- **路由层**：通过`State`提取器注入Service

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
domain/{entity} (领域模型层，业务规则验证)
  ↓
infrastructure/repository_impl (数据访问层)
  ↓
数据库/缓存
```

### 依赖注入流程

```
main.rs
  ↓
初始化基础设施 (数据库、缓存)
  ↓
app.rs
  ↓
创建Repository (infrastructure)
  ↓
创建Service (application)
  ↓
创建Router (api-host)
  ↓
注入State到路由处理器
```

---

## 文件组织规范

### 命名规范

1. **领域模型**：`{entity}.rs`（小写，单数）
2. **Repository接口**：`repository.rs`（在application中）
3. **Repository实现**：`repository_impl.rs`（在infrastructure中）
4. **Service**：`{entity}_service.rs`
5. **路由**：`{entity}.rs`（在api-host/routes中）
6. **中间件**：`{name}.rs`（在api-host/middleware中）

### 模块导出规范

每个crate的`lib.rs`应该：
1. 声明所有模块：`pub mod {module};`
2. 导出公共API：`pub use {module}::{Item};`
3. 只导出必要的公共接口

---

## 关键设计模式

### 1. 依赖倒置（Dependency Inversion）

- **接口定义在上层**：Repository trait在application层定义
- **实现在下层**：Repository实现在infrastructure层
- **好处**：解耦业务逻辑和技术实现

### 2. 分层架构（Layered Architecture）

- **清晰的层次划分**：shared → domain → application/infrastructure → api-host
- **单向依赖**：上层依赖下层，下层不依赖上层
- **好处**：易于维护和测试

### 3. 依赖注入（Dependency Injection）

- **构造函数注入**：Service通过构造函数接收Repository
- **State注入**：路由通过State提取器接收Service
- **好处**：便于测试和替换实现

---

## 常见问题

### Q1: 为什么Repository trait在application层而不是shared层？

**A**: 
- Repository trait需要依赖domain类型（User、Order）
- 如果放在shared层，会导致shared依赖domain，违反依赖规则
- application层已经依赖domain，所以放在这里更合适

### Q2: 为什么infrastructure可以依赖application？

**A**: 
- infrastructure需要实现application定义的Repository trait
- 这是依赖倒置的体现：接口定义在上层，实现在下层
- 这种依赖是必要的，且不会造成循环依赖

### Q3: shared模块为什么依赖sqlx和redis？

**A**: 
- shared只使用这些库的类型定义，不进行实际操作
- 例如：`sqlx::Error`用于错误类型，`redis::Error`用于错误类型
- 这些是类型依赖，不是功能依赖

---

## 扩展指南

### 添加新业务模块

1. **domain层**：创建`{entity}.rs`，定义领域模型
2. **application层**：
   - 在`repository.rs`中添加`{Entity}Repository` trait
   - 创建`{entity}_service.rs`，实现服务
3. **infrastructure层**：在`repository_impl.rs`中实现Repository
4. **api-host层**：创建`routes/{entity}.rs`，定义路由

### 添加新工具服务

1. **shared层**：定义接口trait（如果需要）
2. **infrastructure层**：实现具体功能
3. **api-host层**：在`app.rs`中初始化并使用

---

## 总结

本项目采用清晰的分层架构和依赖倒置原则：

1. ✅ **shared**：最底层，只提供基础类型和接口
2. ✅ **domain**：领域模型层，包含业务规则
3. ✅ **application**：服务层，定义Repository接口
4. ✅ **infrastructure**：基础设施层，实现所有接口
5. ✅ **api-host**：最顶层，组装所有模块

这种设计确保了：
- 清晰的职责划分
- 避免循环依赖
- 易于测试和维护
- 支持依赖注入
