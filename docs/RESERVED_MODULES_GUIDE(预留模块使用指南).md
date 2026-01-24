# 预留模块使用指南

> 本文档说明如何使用项目中的预留模块（BaseRepository、BaseService），以及如何与现有业务模块集成。

---

## 一、BaseRepository（基础仓储工具）

### 1.1 定位与用途

`BaseRepository` 位于 `infrastructure/src/repository/base_repository.rs`，提供通用的数据库连接获取和错误处理工具函数，供各个实体的 Repository 复用。

### 1.2 提供的工具函数

| 函数 | 说明 | 用途 |
|------|------|------|
| `map_db_error()` | 将数据库错误映射为 `AppError::Internal` | 统一错误处理 |
| `get_write_conn()` | 获取写连接（用于插入、更新、删除） | 从写连接池获取连接 |
| `get_read_conn()` | 获取读连接（用于查询） | 从读连接池获取连接（支持读写分离） |
| `PgConn` | PostgreSQL 连接类型别名 | 简化类型声明 |

### 1.3 使用方式

**在 Repository 实现中导入并使用：**

```rust
// infrastructure/src/repository/sys_user/repository.rs
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn, PgConn};

// 在方法中使用
async fn save(&self, user: SysUser) -> Result<()> {
    let pool = self.pool.clone();
    tokio::task::spawn_blocking(move || {
        let mut conn = get_write_conn(&pool)?;  // 使用工具函数获取连接
        // ... 数据库操作
        diesel::insert_into(sys_user::table)
            .values(&user)
            .execute(&mut conn)
            .map_err(map_db_error)?;  // 使用工具函数映射错误
        Ok(())
    })
    .await
    .map_err(|e| map_db_error(e))?
}
```

### 1.4 已集成示例

- ✅ `DieselSysUserRepository` - 已使用 BaseRepository 工具函数
- ✅ `DieselSysRoleRepository` - 已使用 BaseRepository 工具函数

### 1.5 优势

- **减少重复代码**：所有 Repository 共享相同的连接获取和错误处理逻辑
- **统一错误处理**：所有数据库错误都通过 `map_db_error` 统一转换
- **支持读写分离**：`get_read_conn` 和 `get_write_conn` 自动选择正确的连接池
- **易于维护**：连接获取逻辑集中管理，修改时只需更新一处

---

## 二、BaseService / IBaseService（基础服务）

### 2.1 定位与用途

`BaseService` 和 `IBaseService` 位于 `application/src/service/base_service.rs`，提供通用服务能力（如缓存访问），供所有业务服务使用。

### 2.2 IBaseService Trait

```rust
pub trait IBaseService: Send + Sync {
    /// 获取缓存服务
    fn cache(&self) -> Option<Arc<CacheService>>;
}
```

**说明**：
- 所有业务服务都应实现此 trait
- 提供统一的缓存服务访问接口
- 虽然使用了 `#[async_trait]`，但当前 `cache()` 是同步方法（为未来异步扩展预留）

### 2.3 BaseService 实现

```rust
pub struct BaseService;

impl BaseService {
    pub fn new() -> Self {
        Self
    }
    
    /// 获取缓存服务（返回全局缓存服务实例）
    pub fn get_cache(&self) -> Arc<CacheService> {
        get_cache_service()
    }
}

impl IBaseService for BaseService {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(self.get_cache())
    }
}
```

### 2.4 在业务服务中使用

**方式一：组合 BaseService（推荐）**

```rust
// application/src/service/sys_user/service.rs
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
}

// 实现 IBaseService trait
impl IBaseService for SysUserService {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(self.cache())
    }
}
```

**方式二：直接实现 IBaseService（如果不需要 BaseService 的其他功能）**

```rust
impl IBaseService for MyService {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(get_cache_service())  // 直接获取全局缓存服务
    }
}
```

### 2.5 已集成示例

- ✅ `SysUserService` - 已组合 BaseService 并实现 IBaseService
- ✅ `SysRoleService` - 已组合 BaseService 并实现 IBaseService

### 2.6 使用缓存服务

在业务方法中使用缓存：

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

### 2.7 优势

- **统一缓存访问**：所有服务通过 `IBaseService::cache()` 访问缓存
- **易于扩展**：未来可以添加日志、监控等通用能力
- **类型安全**：通过 trait 确保所有服务都提供缓存能力
- **灵活实现**：可以选择组合 BaseService 或直接实现 trait

---

## 三、与现有模块集成

### 3.1 Repository 集成

所有新的 Repository 实现都应使用 BaseRepository 工具函数：

```rust
// 1. 导入工具函数
use crate::repository::base_repository::{map_db_error, get_write_conn, get_read_conn};

// 2. 在方法中使用
async fn save(&self, entity: MyEntity) -> Result<()> {
    let pool = self.pool.clone();
    tokio::task::spawn_blocking(move || {
        let mut conn = get_write_conn(&pool)?;
        // ... 数据库操作
        diesel::insert_into(my_table::table)
            .values(&entity)
            .execute(&mut conn)
            .map_err(map_db_error)?;
        Ok(())
    })
    .await
    .map_err(|e| map_db_error(e))?
}
```

### 3.2 Service 集成

所有新的 Service 都应实现 `IBaseService` trait：

```rust
// 1. 导入 BaseService
use super::base_service::{IBaseService, BaseService};

// 2. 在结构体中组合 BaseService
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
}

// 4. 实现 IBaseService trait
impl IBaseService for MyService {
    fn cache(&self) -> Option<Arc<CacheService>> {
        Some(self.base_service.get_cache())
    }
}
```

---

## 四、设计说明

### 4.1 为什么 BaseRepository 是工具函数而非基类？

- **灵活性**：Rust 不支持继承，使用组合更灵活
- **零开销**：工具函数是零开销抽象，编译时内联
- **解耦**：Repository 不需要继承，只需导入使用

### 4.2 为什么 BaseService 使用组合而非继承？

- **Rust 特性**：Rust 不支持继承，使用组合是标准做法
- **灵活性**：Service 可以选择是否使用 BaseService
- **可测试性**：可以轻松 mock BaseService 进行测试

### 4.3 为什么 IBaseService 使用 `#[async_trait]` 但方法是同步的？

- **未来扩展**：为未来可能的异步方法预留（如 `async fn cache()`）
- **一致性**：保持与其他 async trait 的一致性
- **当前实现**：当前 `cache()` 是同步的，直接返回即可

---

## 五、最佳实践

1. **新 Repository**：始终使用 BaseRepository 工具函数，避免重复实现连接获取和错误处理
2. **新 Service**：始终实现 `IBaseService` trait，组合 `BaseService` 获取通用能力
3. **缓存使用**：在需要缓存的地方，通过 `self.cache()` 访问缓存服务
4. **错误处理**：数据库错误统一使用 `map_db_error` 转换
5. **连接选择**：写操作使用 `get_write_conn`，读操作使用 `get_read_conn`（支持读写分离）

---

## 六、总结

- ✅ **BaseRepository**：提供工具函数，已集成到所有 Repository 实现中
- ✅ **BaseService / IBaseService**：提供通用服务能力，已集成到所有 Service 实现中
- ✅ **预留模块已打通**：与现有 sys_user、sys_role 模块完全集成
- ✅ **扩展路径清晰**：新模块可以按照本文档的指南快速集成预留模块

通过使用预留模块，可以减少重复代码，提高代码质量和可维护性。
