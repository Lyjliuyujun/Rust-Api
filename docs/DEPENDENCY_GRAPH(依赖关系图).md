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
┌───▼────┐ ┌──▼──────┐ ┌─▼──────────┐
│application│infrastructure│  shared   │
│ (服务层) │ (基础设施) │ (共享接口) │
└───┬────┘ └──┬──────┘ └─┬──────────┘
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
├── redis (Redis类型，仅类型)
└── async-trait (异步trait支持)
```

**被依赖**：
- application
- infrastructure
- api-host

---

### 2. application（应用服务层）

```
application
├── shared
│   ├── error (错误类型)
│   ├── types (共享类型)
│   ├── result (响应格式)
│   └── crypto (PasswordService trait)
├── infrastructure
│   ├── models (业务模型：SysUser、SysRole 等)
│   └── repository (Repository trait：SysUserRepository 等)
├── tokio (异步运行时)
├── async-trait (异步trait支持)
├── serde (序列化)
├── anyhow (错误处理)
└── uuid (UUID类型)
```

**被依赖**：
- api-host

---

### 3. infrastructure（基础设施层）

```
infrastructure
├── shared
│   ├── error (错误类型)
│   ├── types (共享类型)
│   ├── result (响应格式)
│   └── crypto (PasswordService trait)
├── tokio (异步运行时)
├── serde, serde_json (序列化)
├── anyhow, thiserror (错误处理)
├── tracing, tracing-subscriber (日志)
├── config (配置管理)
├── diesel (数据库 ORM / 查询构建器)
├── redis, moka (缓存)
├── reqwest (HTTP客户端)
├── async-trait (异步trait支持)
├── chrono, uuid (工具类型)
└── argon2 (密码加密)
```

**被依赖**：
- api-host

---

### 4. api-host（API入口）

```
api-host
├── shared
│   ├── error (错误类型)
│   ├── types (共享类型)
│   ├── result (响应格式)
│   └── crypto (PasswordService trait)
├── infrastructure (使用 Repository trait 和 models)
├── application
│   ├── SysUserService (系统用户服务)
│   ├── SysRoleService (系统角色服务)
│   └── IBaseService (基础服务接口)
├── infrastructure
│   ├── AppConfig (配置)
│   ├── DatabasePool (数据库连接池)
│   ├── CacheService (缓存服务)
│   ├── Argon2PasswordService (密码服务)
│   ├── DieselSysUserRepository, DieselSysRoleRepository (Repository实现)
│   └── SysUserRepository (Repository trait)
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
   - ✅ shared 不依赖 application、infrastructure

2. **application → shared, infrastructure**
   - ✅ application 依赖 shared 和 infrastructure（使用 Repository trait 和 models）
   - ✅ application 通过 infrastructure 的 Repository trait 访问数据

3. **infrastructure → shared**
   - ✅ infrastructure 依赖 shared（定义 Repository trait 和实现，提供技术基础设施）
   - ✅ infrastructure 不依赖 api-host

5. **api-host → 所有模块**
   - ✅ api-host 可以依赖所有模块
   - ✅ api-host 是最顶层，负责组装

### ❌ 禁止的依赖关系

1. **shared → application/infrastructure**
   - ❌ shared 不能依赖任何业务模块

2. **application → api-host**
   - ❌ application 不能依赖 api-host（避免循环依赖）

3. **application → infrastructure**
   - ✅ application 可以依赖 infrastructure（使用 Repository trait 和 models）

4. **infrastructure → api-host**
   - ❌ infrastructure 不能依赖 api-host

---

## 接口定义与实现关系

### Repository 接口

```
定义位置：infrastructure/src/repository/{entity}/mod.rs
├── SysUserRepository trait（定义在infrastructure层）
└── （sys_role 不使用 trait，直接使用具体类型）

实现位置：infrastructure/src/repository/{entity}/repository.rs
├── DieselSysUserRepository (实现 SysUserRepository trait)
└── DieselSysRoleRepository (直接实现，不使用 trait)

说明：
- sys_user 使用 trait 方式（展示可测试性和可替换性）
- sys_role 使用具体类型方式（展示更直接和性能略好的方式）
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
│ application/service  │ 服务层（业务规则验证和流程编排）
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
│ - 创建AppState       │
│ - 创建Router         │
│ - 注入State          │
└──────┬───────────────┘
       │
       ▼
┌──────────────────────┐
│ routes/{entity}/handlers.rs │ 路由处理器
│ - 通过State<AppState>提取服务 │
│ - 处理HTTP请求       │
└──────────────────────┘
```

---

## 模块职责矩阵

| 模块 | 定义接口 | 实现接口 | 业务逻辑 | 技术实现 |
|------|---------|---------|---------|---------|
| shared | ✅ | ❌ | ❌ | ❌ |
| application | ✅ | ❌ | ✅ | ❌ |
| infrastructure | ❌ | ✅ | ❌ | ✅ |
| api-host | ❌ | ❌ | ❌ | ✅ |

---

## 总结

本项目采用清晰的分层架构：

1. ✅ **shared**：最底层，提供基础类型和接口
2. ✅ **application**：服务层，实现业务流程编排（Service不使用Service trait，但实现`IBaseService`）
3. ✅ **infrastructure**：基础设施层，定义Repository trait并实现，提供技术基础设施
4. ✅ **api-host**：最顶层，组装所有模块，通过`AppState`和`State`注入服务

**重要说明**：
- ✅ **Repository trait 定义在 infrastructure 层**，Service 文件中直接使用 `use infrastructure::{Entity}Repository;` 导入
- ✅ **Service 不使用 Service trait**：各实体的 Service 采用独立实现方式，但都实现 `IBaseService` trait 提供通用能力
- ✅ **Repository 设计差异**：`sys_user` 使用 trait（`Arc<dyn SysUserRepository>`），`sys_role` 使用具体类型（`Arc<DieselSysRoleRepository>`）。这是**有意展示两种方式**，供开发者参考选择。
- ✅ **Handler 使用 State 注入**：所有路由处理器通过 `State<AppState>` 获取服务实例，避免重复创建
- ✅ **预留模块已集成**：所有 Repository 使用 BaseRepository 工具函数，所有 Service 实现 IBaseService 并组合 BaseService

这种设计确保了：
- ✅ 清晰的职责划分
- ✅ 避免循环依赖
- ✅ 易于测试和维护
- ✅ 高性能的服务复用（通过State注入）
- ✅ 统一的通用能力（通过IBaseService）
