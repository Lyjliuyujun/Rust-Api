# 配置管理说明

## 概述

项目配置系统支持从多个来源加载配置，优先级从低到高：
1. 配置文件（`config/app.toml` 或通过环境变量指定的路径）
2. 环境特定配置文件（`config/app.{ENV}.toml`）
3. 环境变量（`APP__*` 前缀，优先级最高）

## 配置文件路径配置

### 方式一：使用 CONFIG_PATH（推荐用于单文件配置）

指定完整的配置文件路径：

```bash
# Windows PowerShell
$env:CONFIG_PATH = "C:\config\production.toml"

# Linux/macOS
export CONFIG_PATH=/etc/rust-api/production.toml
```

### 方式二：使用 CONFIG_DIR（推荐用于多环境配置）

指定配置文件目录，系统会自动查找 `app.toml` 和 `app.{ENV}.toml`：

```bash
# Windows PowerShell
$env:CONFIG_DIR = "C:\config"
$env:ENV = "production"

# Linux/macOS
export CONFIG_DIR=/etc/rust-api
export ENV=production
```

### 方式三：使用默认路径（开发环境）

如果不设置 `CONFIG_PATH` 或 `CONFIG_DIR`，默认使用相对路径：
- `config/app.toml`
- `config/app.{ENV}.toml`（如果设置了 `ENV` 环境变量）

## 配置文件格式

配置文件使用 TOML 格式，示例 `config/app.toml`：

```toml
[database]
master_url = "postgresql://postgres:postgres@localhost:5432/rust_api"
slave_urls = []
max_connections = 50

[redis]
url = "redis://localhost:6379"
max_connections = 10

[server]
host = "0.0.0.0"
port = 3000

[logging]
level = "info"
format = "json"
```

## 环境变量配置

### 环境变量命名规则

使用双下划线 `__` 分隔嵌套字段，例如：
- `APP__DATABASE__MASTER_URL` → `database.master_url`
- `APP__REDIS__URL` → `redis.url`
- `APP__SERVER__PORT` → `server.port`

### 完整配置示例

```bash
# Windows PowerShell
$env:APP__DATABASE__MASTER_URL = "postgresql://user:pass@host:5432/db"
$env:APP__DATABASE__MAX_CONNECTIONS = "50"
$env:APP__REDIS__URL = "redis://host:6379"
$env:APP__REDIS__MAX_CONNECTIONS = "10"
$env:APP__SERVER__HOST = "0.0.0.0"
$env:APP__SERVER__PORT = "3000"
$env:APP__LOGGING__LEVEL = "info"
$env:APP__LOGGING__FORMAT = "json"
$env:APP__SWAGGER__ENABLED = "true"
$env:APP__SWAGGER__AUTO_OPEN = "true"
$env:APP__SNOWFLAKE__MACHINE_ID = "5"
$env:APP__SNOWFLAKE__DATACENTER_ID = "1"
```

```bash
# Linux/macOS
export APP__DATABASE__MASTER_URL="postgresql://user:pass@host:5432/db"
export APP__DATABASE__MAX_CONNECTIONS=50
export APP__REDIS__URL="redis://host:6379"
export APP__REDIS__MAX_CONNECTIONS=10
export APP__SERVER__HOST="0.0.0.0"
export APP__SERVER__PORT=3000
export APP__LOGGING__LEVEL="info"
export APP__LOGGING__FORMAT="json"
export APP__SWAGGER__ENABLED="true"
export APP__SWAGGER__AUTO_OPEN="true"
export APP__SNOWFLAKE__MACHINE_ID="5"
export APP__SNOWFLAKE__DATACENTER_ID="1"
```

## 使用场景示例

### 场景1：开发环境（使用默认配置文件）

```bash
# 不需要设置任何环境变量
# 直接运行，使用 config/app.toml
cargo run --bin api-host
```

### 场景2：生产环境（使用自定义配置文件路径）

```bash
# Windows PowerShell
$env:CONFIG_PATH = "C:\app\config\production.toml"
cargo run --bin api-host

# Linux/macOS
export CONFIG_PATH=/etc/rust-api/production.toml
cargo run --bin api-host
```

### 场景3：多环境配置（使用配置目录）

```bash
# Windows PowerShell
$env:CONFIG_DIR = "C:\app\config"
$env:ENV = "production"  # 会加载 app.production.toml
cargo run --bin api-host

# Linux/macOS
export CONFIG_DIR=/etc/rust-api
export ENV=production
cargo run --bin api-host
```

### 场景4：完全使用环境变量（容器化部署）

```bash
# Docker/Kubernetes 环境变量
export APP__DATABASE__MASTER_URL="postgresql://user:pass@db:5432/rust_api"
export APP__REDIS__URL="redis://redis:6379"
export APP__SERVER__PORT=8080

# 不需要配置文件
cargo run --bin api-host
```

### 场景5：环境变量覆盖部分配置

```bash
# 使用配置文件作为基础，但用环境变量覆盖敏感信息
export CONFIG_PATH=/etc/rust-api/config.toml
export APP__DATABASE__MASTER_URL="postgresql://prod_user:prod_pass@prod_host:5432/prod_db"
export APP__REDIS__URL="redis://prod_redis:6379"

cargo run --bin api-host
```

## 配置项详细说明

### 数据库配置

```toml
[database]
master_url = "postgresql://user:password@host:5432/database"  # 主数据库连接字符串（必需）
slave_urls = []  # 从数据库连接字符串列表（可选，用于读写分离）
max_connections = 50  # 最大连接数
```

### Redis 配置

```toml
[redis]
url = "redis://localhost:6379"  # Redis 连接字符串（必需）
max_connections = 10  # 最大连接数
```

### 服务器配置

```toml
[server]
host = "0.0.0.0"  # 监听地址
port = 3000       # 监听端口
```

### 日志配置

```toml
[logging]
level = "info"    # 日志级别：trace, debug, info, warn, error
format = "json"   # 日志格式：json 或 text
```

### Swagger 配置

```toml
[swagger]
enabled = true      # 是否启用 Swagger UI（开发环境建议 true，生产环境建议 false）
auto_open = true    # 启动时是否自动打开浏览器（仅开发环境）
```

### 雪花ID配置

```toml
[snowflake]
machine_id = 5      # 机器ID，范围 0-31（5位）
datacenter_id = 1   # 数据中心ID，范围 0-31（5位）
```

**雪花ID配置说明**：
- 系统会自动合并 `datacenter_id` 和 `machine_id` 为 10位机器标识
- 合并公式：`combined_machine_id = (datacenter_id << 5) | machine_id`
- 合并后的范围：0-1023（10位）
- **重要**：不同服务器实例应使用不同的 `machine_id` 或 `datacenter_id` 组合，确保生成的ID唯一性
- 示例：
  - 服务器1：`datacenter_id=1, machine_id=1` → combined_id=33
  - 服务器2：`datacenter_id=1, machine_id=2` → combined_id=34
  - 服务器3：`datacenter_id=2, machine_id=1` → combined_id=65

### JWT 配置

```toml
[jsonwebtoken]
enable = true
issuer = "http://127.0.0.1:8888"      # Token 发行者
audience = "http://127.0.0.1:8888"     # Token 受众
securityKey = "your-secret-key-here"   # 密钥（至少32字节）
expires = 120                          # Access Token 过期时间（分钟）
refreshExpires = 10080                 # Refresh Token 过期时间（分钟）
```

## 配置验证

应用启动时会自动验证必需配置项：
- `database.master_url` - 数据库连接字符串（必需）
- `redis.url` - Redis 连接字符串（必需）
- `snowflake.machine_id` - 机器ID（必需，范围 0-31）
- `snowflake.datacenter_id` - 数据中心ID（必需，范围 0-31）

如果缺少必需配置或配置值超出范围，应用会显示详细的错误信息，指导如何配置。

## 配置优先级示例

假设有以下配置：

**config/app.toml:**
```toml
[server]
port = 3000
host = "127.0.0.1"
```

**环境变量:**
```bash
export APP__SERVER__PORT=8080
```

**最终结果:**
- `server.port` = `8080`（环境变量优先级更高）
- `server.host` = `127.0.0.1`（来自配置文件）

## 最佳实践

1. **开发环境**：使用默认的 `config/app.toml` 文件
2. **生产环境**：
   - 使用 `CONFIG_PATH` 指向生产配置文件
   - 或使用 `CONFIG_DIR` + `ENV` 实现多环境配置
   - 敏感信息（如密码）通过环境变量设置
3. **容器化部署**：完全使用环境变量，不依赖配置文件
4. **安全建议**：
   - 不要在配置文件中硬编码密码
   - 使用环境变量或密钥管理服务（如 AWS Secrets Manager）
   - 配置文件权限设置为仅所有者可读（`chmod 600`）

## 故障排查

### 错误：数据库连接字符串未配置

**原因**：`database.master_url` 为空

**解决方案**：
1. 检查配置文件是否存在且包含 `database.master_url`
2. 设置环境变量 `APP__DATABASE__MASTER_URL`
3. 检查 `CONFIG_PATH` 或 `CONFIG_DIR` 是否正确

### 错误：配置文件未找到

**原因**：指定的配置文件路径不存在

**解决方案**：
1. 检查 `CONFIG_PATH` 或 `CONFIG_DIR` 路径是否正确
2. 检查文件权限
3. 使用绝对路径而不是相对路径

### 错误：配置加载失败

**原因**：配置文件格式错误或环境变量格式错误

**解决方案**：
1. 验证 TOML 文件格式是否正确
2. 检查环境变量命名是否正确（使用双下划线 `__`，前缀 `APP__`）
3. 查看详细错误信息中的具体字段

### 错误：雪花ID生成器初始化失败

**错误信息**：
```
machine_id 超出有效范围: XXX（必须在 0-1023 之间）
```

**原因**：`machine_id` 或 `datacenter_id` 配置值超出范围

**解决方案**：
- `machine_id` 范围：0-31（5位）
- `datacenter_id` 范围：0-31（5位）
- 系统会自动合并为 10位机器标识（范围 0-1023）
- 检查配置文件中的 `[snowflake]` 配置项

### 错误：雪花ID生成器已初始化

**错误信息**：
```
雪花ID生成器已经初始化，无法更改 machine_id
```

**原因**：雪花ID生成器只能初始化一次，无法在运行时更改

**解决方案**：
- 重启应用以重新初始化
- 确保所有服务器实例使用不同的 `machine_id` 或 `datacenter_id` 组合

## 迁移指南

### 从硬编码配置迁移

如果你之前使用硬编码配置，现在需要：

1. **创建配置文件** `config/app.toml`：
```toml
[database]
master_url = "你的数据库连接字符串"
max_connections = 50

[redis]
url = "你的Redis连接字符串"
max_connections = 10

[server]
host = "0.0.0.0"
port = 3000

[logging]
level = "info"
format = "json"
```

2. **或使用环境变量**：
```bash
export APP__DATABASE__MASTER_URL="你的数据库连接字符串"
export APP__REDIS__URL="你的Redis连接字符串"
```

3. **重新编译和运行**：
```bash
cargo build --release
./target/release/api-host
```

现在配置可以在不重新编译的情况下修改！
