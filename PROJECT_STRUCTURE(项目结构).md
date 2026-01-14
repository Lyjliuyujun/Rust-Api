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
│       ├── types.rs             # 共享类型（UserId、OrderId等）
│       ├── result.rs            # API响应格式
│       └── crypto.rs             # 密码服务接口定义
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
│       ├── repository.rs        # Repository接口定义（UserRepository、OrderRepository）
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
├── api-host/                    # API入口
│   ├── Cargo.toml
│   ├── config/
│   │   └── app.toml             # 应用配置文件
│   └── src/
│       ├── main.rs              # 程序入口
│       ├── app.rs               # 应用组装
│       ├── openapi.rs           # OpenAPI文档定义
│       ├── macros.rs            # 路由宏定义（简化OpenAPI注解）
│       ├── routes/              # 路由模块
│       │   ├── mod.rs
│       │   ├── health.rs        # 健康检查路由
│       │   ├── user.rs          # 用户路由
│       │   ├── order.rs         # 订单路由
│       │   └── user_example.rs  # 示例文件（展示宏的使用）
│       └── middleware/          # 中间件模块
│           ├── mod.rs
│           └── auth.rs          # 认证中间件
│
└── migrations/                  # 数据库迁移
    └── README.md                # 迁移说明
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
| `types.rs` | 共享类型 | `UserId`、`OrderId`、`Pagination` 等 |
| `result.rs` | API响应格式 | `ApiResult<T>` 统一响应结构 |
| `crypto.rs` | 密码服务接口 | `PasswordService` trait |

**关键设计**：
- ✅ 定义接口（trait），不实现具体逻辑
- ✅ 可以被所有模块依赖
- ✅ 提供统一的错误处理和响应格式

---

### 2. domain（领域模型层）

**路径**：`domain/`

**职责**：定义业务领域模型和领域规则

**依赖关系**：
- 依赖：`shared`（使用类型和错误处理）
- 被依赖：`application`、`infrastructure`、`shared`

**核心文件**：

| 文件 | 说明 | 关键内容 |
|------|------|---------|
| `user.rs` | 用户领域模型 | `User` 实体，用户创建逻辑 |
| `order.rs` | 订单领域模型 | `Order` 实体，订单状态流转规则 |
| `events.rs` | 领域事件 | `DomainEvent` 枚举，各种领域事件 |

**关键设计**：
- ✅ 包含业务规则和领域逻辑
- ✅ 不依赖基础设施（数据库、缓存等）
- ✅ 实体方法应该是纯函数
- ✅ 状态流转规则在实体内部定义

**示例**：
```rust
// domain/src/order.rs
impl Order {
    pub fn transition_to(mut self, new_status: OrderStatus) -> Result<Self> {
        // 领域规则验证
        self.validate_transition(new_status)?;
        self.status = new_status;
        Ok(self)
    }
}
```

---

### 3. application（应用服务层）

**路径**：`application/`

**职责**：实现业务流程编排，协调领域模型和基础设施

**依赖关系**：
- 依赖：`shared`、`domain`
- 被依赖：`api-host`
- **不依赖**：`infrastructure`（避免循环依赖）

**核心文件**：

| 文件 | 说明 | 关键内容 |
|------|------|---------|
| `repository.rs` | Repository接口定义 | `UserRepository`、`OrderRepository` trait |
| `user_service.rs` | 用户服务 | `UserService`，用户创建、查询、密码验证 |
| `order_service.rs` | 订单服务 | `OrderService`，订单创建、状态更新 |

**关键设计**：
- ✅ 不包含核心业务规则（规则在domain层）
- ✅ 负责流程编排和事务管理
- ✅ 通过依赖注入获取Repository和工具服务
- ✅ 所有方法都是异步的

**示例**：
```rust
// application/src/user_service.rs
pub struct UserService {
    user_repo: Arc<dyn UserRepository>,
    password_service: Arc<dyn PasswordService>,
}

impl UserService {
    pub async fn create_user(&self, cmd: CreateUserCommand) -> Result<UserId> {
        // 1. 业务规则验证（调用domain方法）
        // 2. 调用Repository保存
        // 3. 发布领域事件（可选）
    }
}
```

---

### 4. infrastructure（基础设施层）

**路径**：`infrastructure/`

**职责**：提供技术基础设施的具体实现

**依赖关系**：
- 依赖：`shared`、`domain`
- 被依赖：`api-host`
- **不依赖**：`application`（避免循环依赖）

**核心文件**：

| 文件 | 说明 | 关键内容 |
|------|------|---------|
| `config.rs` | 配置管理 | `AppConfig`，配置加载和解析 |
| `logging.rs` | 日志初始化 | `init_logging()`，日志系统初始化 |
| `database.rs` | 数据库连接池 | `DatabasePool`，支持读写分离 |
| `cache.rs` | 缓存服务 | `CacheService`，多级缓存（本地+Redis） |
| `crypto.rs` | 密码服务实现 | `Argon2PasswordService`，密码哈希和验证 |
| `http_client.rs` | HTTP客户端 | `HttpClient`，外部HTTP请求封装 |
| `repository_impl.rs` | Repository实现 | `SqlxUserRepository`、`SqlxOrderRepository` |

**关键设计**：
- ✅ 实现shared模块定义的接口
- ✅ 包含所有技术细节（数据库操作、缓存操作等）
- ✅ 不包含业务逻辑

**示例**：
```rust
// infrastructure/src/repository_impl.rs
#[async_trait]
impl UserRepository for SqlxUserRepository {
    async fn save(&self, user: User) -> Result<()> {
        // 数据库操作实现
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
| `main.rs` | 程序入口 | 初始化日志、数据库、缓存，启动服务器 |
| `app.rs` | 应用组装 | `create_app()`，组装所有依赖和路由 |
| `openapi.rs` | OpenAPI文档 | `ApiDoc`，Swagger UI 文档定义 |
| `routes/health.rs` | 健康检查路由 | `/health` 端点 |
| `routes/user.rs` | 用户路由 | `/api/users` 相关端点 |
| `routes/order.rs` | 订单路由 | `/api/orders` 相关端点 |
| `middleware/auth.rs` | 认证中间件 | JWT验证中间件 |

**关键设计**：
- ✅ 组装所有依赖（Repository、Service等）
- ✅ 定义HTTP路由和处理器
- ✅ 应用中间件（认证、日志等）
- ✅ 处理HTTP请求和响应

**示例**：
```rust
// api-host/src/app.rs
pub async fn create_app() -> Result<Router> {
    // 1. 创建Repository
    // 2. 创建Service
    // 3. 创建路由
    // 4. 应用中间件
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
                  │   domain    │
                  │  (领域模型) │
                  └─────────────┘
```

### 依赖规则

1. **shared** → 无业务依赖（只依赖标准库和基础工具库）
2. **domain** → `shared`（使用类型和错误处理）
3. **application** → `shared`、`domain`（不依赖infrastructure）
4. **infrastructure** → `shared`、`domain`（不依赖application）
5. **api-host** → 所有模块（负责组装）

### 为什么这样设计？

- ✅ **避免循环依赖**：application和infrastructure不互相依赖
- ✅ **依赖倒置**：application定义Repository接口，infrastructure实现接口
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
domain/{entity} (领域模型层)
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

## 关键设计模式

### 1. Repository模式

**定义**：在shared模块定义接口，在infrastructure模块实现

**优点**：
- 解耦业务逻辑和数据访问
- 便于测试（可以mock Repository）
- 支持多种数据源（数据库、缓存、文件等）

**示例**：
```rust
// shared/src/repository.rs (接口定义)
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: User) -> Result<()>;
}

// infrastructure/src/repository_impl.rs (具体实现)
impl UserRepository for SqlxUserRepository {
    async fn save(&self, user: User) -> Result<()> {
        // 数据库操作
    }
}
```

### 2. 依赖注入模式

**定义**：通过构造函数注入依赖，而不是在内部创建

**优点**：
- 降低耦合
- 便于测试
- 支持不同的实现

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

### 3. 领域驱动设计（DDD）

**定义**：业务规则封装在领域模型中

**优点**：
- 业务逻辑集中
- 易于理解和维护
- 不依赖技术细节

**示例**：
```rust
// domain/src/order.rs
impl Order {
    pub fn transition_to(mut self, new_status: OrderStatus) -> Result<Self> {
        // 领域规则验证
        self.validate_transition(new_status)?;
        self.status = new_status;
        Ok(self)
    }
}
```

---

## 文件命名规范

### 领域模型
- 文件名：`{entity}.rs`（小写，单数）
- 结构体名：`{Entity}`（首字母大写）
- 示例：`user.rs` → `User`

### Repository
- 接口：`{Entity}Repository`（在shared/src/repository.rs中）
- 实现：`Sqlx{Entity}Repository`（在infrastructure/src/repository_impl.rs中）
- 示例：`UserRepository`、`SqlxUserRepository`

### Service
- 文件名：`{entity}_service.rs`
- 结构体名：`{Entity}Service`
- 示例：`user_service.rs` → `UserService`

### 路由
- 文件名：`{entity}.rs`
- 函数名：`{action}_{entity}`
- 示例：`user.rs` → `create_user`、`get_user`

### 中间件
- 文件名：`{name}.rs`
- 函数名：`{name}_middleware`
- 示例：`auth.rs` → `auth_middleware`

---

## 总结

本文档梳理了Rust-Api项目的完整结构，包括：

1. ✅ **5个核心模块**：shared、domain、application、infrastructure、api-host
2. ✅ **清晰的职责划分**：每层职责单一，边界清晰
3. ✅ **依赖关系**：避免循环依赖，依赖倒置
4. ✅ **设计模式**：Repository模式、依赖注入、DDD

**下一步**：
- 阅读 [DEVELOPMENT_GUIDE(开发指导).md](./DEVELOPMENT_GUIDE(开发指导).md) 学习如何开发新功能
- 查看示例代码理解实际实现
