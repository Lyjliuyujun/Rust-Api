# 依赖关系图

本文档以图形化的方式展示各 crate 之间的依赖关系。

---

## 依赖关系层次图

```
┌─────────────────────────────────────────────┐
│            api-host (最顶层)                 │
│  ┌─────────────────────────────────────┐   │
│  │ 职责：HTTP服务、路由、中间件          │   │
│  │ 依赖：所有其他模块                    │   │
│  └─────────────────────────────────────┘   │
└──────────────┬──────────────────────────────┘
               │
    ┌──────────┼──────────┬──────────────┐
    │          │          │              │
┌───▼────┐ ┌──▼──────┐ ┌─▼──────────┐ ┌▼──────────┐
│application│infrastructure│  shared   │ │  domain  │
│ (服务层) │ (基础设施) │ (共享接口) │ │(领域模型) │
└───┬────┘ └──┬──────┘ └─┬──────────┘ └┬──────────┘
    │          │          │             │
    └──────────┼──────────┼─────────────┘
               │          │
               └──────────┘
```

---

## 详细依赖关系

### 1. shared（共享模块）

```
shared
├── serde (序列化)
├── serde_json (JSON序列化)
├── thiserror (错误处理)
├── anyhow (错误处理)
├── uuid (UUID类型)
├── chrono (时间类型)
├── sqlx (数据库类型，仅类型)
├── redis (Redis类型，仅类型)
└── async-trait (异步trait支持)
```

**被依赖**：
- domain
- application
- infrastructure
- api-host

---

### 2. domain（领域模型层）

```
domain
├── shared
│   ├── error (错误类型)
│   ├── types (共享类型)
│   └── result (响应格式)
├── serde (序列化)
├── uuid (UUID类型)
└── chrono (时间类型)
```

**被依赖**：
- application
- infrastructure

---

### 3. application（应用服务层）

```
application
├── shared
│   ├── error (错误类型)
│   ├── types (共享类型)
│   ├── result (响应格式)
│   └── crypto (PasswordService trait)
├── domain
│   ├── User (用户模型)
│   ├── Order (订单模型)
│   └── DomainEvent (领域事件)
├── tokio (异步运行时)
├── async-trait (异步trait支持)
├── serde (序列化)
├── anyhow (错误处理)
└── uuid (UUID类型)
```

**被依赖**：
- infrastructure (Repository实现需要Repository trait)
- api-host

---

### 4. infrastructure（基础设施层）

```
infrastructure
├── shared
│   ├── error (错误类型)
│   ├── types (共享类型)
│   ├── result (响应格式)
│   └── crypto (PasswordService trait)
├── domain
│   ├── User (用户模型)
│   ├── Order (订单模型)
│   └── DomainEvent (领域事件)
├── application
│   └── repository (Repository trait)
├── tokio (异步运行时)
├── serde, serde_json (序列化)
├── anyhow, thiserror (错误处理)
├── tracing, tracing-subscriber (日志)
├── config (配置管理)
├── sqlx, sea-orm (数据库)
├── redis, moka (缓存)
├── reqwest (HTTP客户端)
├── async-trait (异步trait支持)
├── chrono, uuid (工具类型)
└── argon2 (密码加密)
```

**被依赖**：
- api-host

---

### 5. api-host（API入口）

```
api-host
├── shared
│   ├── error (错误类型)
│   ├── types (共享类型)
│   ├── result (响应格式)
│   └── crypto (PasswordService trait)
├── domain (可选，直接使用领域模型)
├── application
│   ├── UserService (用户服务)
│   ├── OrderService (订单服务)
│   └── repository (Repository trait)
├── infrastructure
│   ├── AppConfig (配置)
│   ├── DatabasePool (数据库连接池)
│   ├── CacheService (缓存服务)
│   ├── Argon2PasswordService (密码服务)
│   └── SqlxUserRepository, SqlxOrderRepository (Repository实现)
├── tokio (异步运行时)
├── axum, tower, tower-http (Web框架)
├── serde, serde_json (序列化)
├── anyhow (错误处理)
├── tracing (日志)
├── utoipa, utoipa-swagger-ui (OpenAPI文档)
└── uuid (UUID类型)
```

**被依赖**：无

---

## 依赖规则验证

### ✅ 正确的依赖关系

1. **shared → 无业务模块**
   - ✅ shared 只依赖标准库和基础工具库
   - ✅ shared 不依赖 domain、application、infrastructure

2. **domain → shared**
   - ✅ domain 只依赖 shared
   - ✅ domain 不依赖 application、infrastructure、api-host

3. **application → shared, domain**
   - ✅ application 依赖 shared 和 domain
   - ✅ application 不依赖 infrastructure（避免循环依赖）

4. **infrastructure → shared, domain, application**
   - ✅ infrastructure 依赖 shared、domain、application
   - ✅ infrastructure 不依赖 api-host

5. **api-host → 所有模块**
   - ✅ api-host 可以依赖所有模块
   - ✅ api-host 是最顶层，负责组装

### ❌ 禁止的依赖关系

1. **shared → domain/application/infrastructure**
   - ❌ shared 不能依赖任何业务模块

2. **domain → application/infrastructure/api-host**
   - ❌ domain 不能依赖服务层和基础设施层

3. **application → infrastructure**
   - ❌ application 不能直接依赖 infrastructure（通过接口解耦）

4. **infrastructure → api-host**
   - ❌ infrastructure 不能依赖 api-host

---

## 接口定义与实现关系

### Repository 接口

```
定义位置：application/src/repository.rs
├── UserRepository trait
└── OrderRepository trait

实现位置：infrastructure/src/repository_impl.rs
├── SqlxUserRepository (实现 UserRepository)
└── SqlxOrderRepository (实现 OrderRepository)
```

### PasswordService 接口

```
定义位置：shared/src/crypto.rs
└── PasswordService trait

实现位置：infrastructure/src/crypto.rs
└── Argon2PasswordService (实现 PasswordService)
```

---

## 数据流向图

### 请求处理流程

```
┌─────────────┐
│ HTTP请求    │
└──────┬──────┘
       │
       ▼
┌─────────────────┐
│ api-host/routes │ 路由层
└──────┬──────────┘
       │
       ▼
┌──────────────────┐
│ api-host/middleware │ 中间件层（认证、日志等）
└──────┬───────────┘
       │
       ▼
┌──────────────────────┐
│ application/service  │ 服务层（业务流程编排）
└──────┬───────────────┘
       │
       ▼
┌──────────────────────┐
│ domain/{entity}      │ 领域模型层（业务规则验证）
└──────┬───────────────┘
       │
       ▼
┌──────────────────────┐
│ infrastructure/repo  │ 数据访问层
└──────┬───────────────┘
       │
       ▼
┌──────────────────────┐
│ 数据库/缓存           │
└──────────────────────┘
```

### 依赖注入流程

```
┌─────────────┐
│ main.rs     │ 程序入口
└──────┬──────┘
       │
       ▼
┌──────────────────────┐
│ infrastructure       │ 初始化基础设施
│ - init_logging()     │
│ - init_database_pool()│
│ - init_cache_service()│
└──────┬───────────────┘
       │
       ▼
┌──────────────────────┐
│ app.rs               │ 应用组装
│ - 创建Repository     │
│ - 创建Service        │
│ - 创建Router         │
└──────┬───────────────┘
       │
       ▼
┌──────────────────────┐
│ routes/{entity}.rs   │ 路由处理器
│ - 注入State(Service) │
│ - 处理HTTP请求       │
└──────────────────────┘
```

---

## 模块职责矩阵

| 模块 | 定义接口 | 实现接口 | 业务逻辑 | 技术实现 |
|------|---------|---------|---------|---------|
| shared | ✅ | ❌ | ❌ | ❌ |
| domain | ❌ | ❌ | ✅ | ❌ |
| application | ✅ | ❌ | ✅ | ❌ |
| infrastructure | ❌ | ✅ | ❌ | ✅ |
| api-host | ❌ | ❌ | ❌ | ✅ |

---

## 总结

本项目采用清晰的分层架构：

1. **shared**：最底层，提供基础类型和接口
2. **domain**：领域模型层，包含业务规则
3. **application**：服务层，定义Repository接口
4. **infrastructure**：基础设施层，实现所有接口
5. **api-host**：最顶层，组装所有模块

这种设计确保了：
- ✅ 清晰的职责划分
- ✅ 避免循环依赖
- ✅ 易于测试和维护
- ✅ 支持依赖注入
