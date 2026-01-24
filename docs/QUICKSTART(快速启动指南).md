# Rust-Api 快速启动指南

## ⏱ 5 分钟快速体验（小白推荐）

若你**第一次**跑本项目，按下面顺序执行即可（需已安装 Rust、Docker、diesel-cli）：

1. **启动数据库与 Redis**：`docker-compose up -d postgres redis`（在 `Rust-Api` 目录下）
2. **等待就绪**：`docker-compose exec postgres pg_isready -U postgres`、`docker-compose exec redis redis-cli ping`
3. **运行迁移**：`$env:DATABASE_URL="postgresql://postgres:postgres@localhost:5432/rust_api"; diesel migration run`（PowerShell）；Linux/macOS 使用 `export DATABASE_URL=...` 后执行 `diesel migration run`
4. **启动服务**：`cargo run --bin api-host`
5. **验证**：浏览器打开 `http://localhost:3000/swagger-ui` 查看 API 文档，或直接调用 API 测试

完成以上步骤后，可访问 `http://localhost:3000/swagger-ui` 查看并调用 API。

---

## 🚀 快速开始（推荐使用 Docker）

### 方式一：使用 Docker Compose（最简单）

如果你已经安装了 Docker，这是最快的启动方式：

#### 1. 启动数据库和 Redis

```powershell
# 在项目根目录创建 docker-compose.yml（如果还没有）
# 然后运行：
docker-compose up -d postgres redis
```

或者手动启动 PostgreSQL 和 Redis：

```powershell
# 启动 PostgreSQL
docker run -d --name postgres -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=rust_api -p 5432:5432 postgres:16-alpine

# 启动 Redis
docker run -d --name redis -p 6379:6379 redis:7-alpine
```

#### 2. 等待数据库就绪（几秒钟）

```powershell
# 检查 PostgreSQL 是否就绪（在 Rust-Api 目录下）
docker-compose exec postgres pg_isready -U postgres

# 检查 Redis 是否就绪
docker-compose exec redis redis-cli ping
```

#### 3. 运行数据库迁移（首次运行**必须**执行）

```powershell
# 在 Rust-Api 目录下
$env:DATABASE_URL="postgresql://postgres:postgres@localhost:5432/rust_api"
diesel migration run
```

#### 4. 运行后端服务

```powershell
cd Rust-Api
cargo run --bin api-host
```

#### 5. 测试 API

打开新的终端窗口，运行：

```powershell
# 创建系统用户（示例）
Invoke-WebRequest -Uri http://localhost:3000/api/sys/users -Method POST -ContentType "application/json" -Body '{"username":"test","email":"test@example.com","password":"123456"}' | Select-Object -ExpandProperty Content

# 获取用户信息（需要替换 {id} 为实际的用户 ID，雪花 ID 格式为数字）
Invoke-WebRequest -Uri http://localhost:3000/api/sys/users/{id} -Method GET | Select-Object -ExpandProperty Content
```

---

## 📋 方式二：手动安装依赖

### Windows 环境

#### 1. 安装 PostgreSQL

```powershell
# 使用 winget 安装
winget install PostgreSQL.PostgreSQL

# 或者下载安装包
# https://www.postgresql.org/download/windows/
```

安装后：
- 默认端口：5432
- 默认用户：postgres
- 设置密码：postgres（或你自定义的密码）

#### 2. 创建数据库

```powershell
# 使用 psql 命令行工具
psql -U postgres

# 在 PostgreSQL 命令行中执行：
CREATE DATABASE rust_api;
\q
```

#### 3. 安装 Redis

```powershell
# 使用 winget 安装
winget install Redis.Redis

# 或者使用 WSL2 中的 Redis
# 或者使用 Docker（推荐）
```

#### 4. 修改配置文件

编辑 `api-host/config/app.toml`，确保配置信息正确：

```toml
[database]
master_url = "postgresql://postgres:你的密码@localhost:5432/rust_api"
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

[swagger]
enabled = true      # 是否启用 Swagger UI
auto_open = true    # 自动打开 Swagger UI

[snowflake]
machine_id = 5      # 机器ID (0-31)
datacenter_id = 1   # 数据中心ID (0-31)
```

**雪花ID配置说明**：
- `machine_id`：机器ID，范围 0-31（5位）
- `datacenter_id`：数据中心ID，范围 0-31（5位）
- 系统会自动合并为 10位机器标识（范围 0-1023）
- 不同服务器实例应使用不同的 `machine_id` 或 `datacenter_id` 组合，确保ID唯一性

#### 5. 运行服务

```powershell
cd Rust-Api
cargo run --bin api-host
```

---

## 🧪 测试 API 端点

### 使用 curl（如果已安装）

```bash
# 创建系统用户
curl -X POST http://localhost:3000/api/sys/users \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","email":"test@example.com","password":"123456"}'

# 获取用户（替换 {id} 为创建用户返回的雪花 ID，数字格式）
curl http://localhost:3000/api/sys/users/{id}
```

### 使用 PowerShell

```powershell
# 访问 Swagger UI（如果启用）
Start-Process http://localhost:3000/swagger-ui

# 创建系统用户
$body = @{
    username = "testuser"
    email = "test@example.com"
    password = "123456"
} | ConvertTo-Json

$response = Invoke-WebRequest -Uri http://localhost:3000/api/sys/users `
    -Method POST `
    -ContentType "application/json" `
    -Body $body
$response.Content | ConvertFrom-Json

# 获取用户（需要先获取创建用户返回的雪花 ID）
$userId = "替换为实际的用户ID（数字）"
$response = Invoke-WebRequest -Uri "http://localhost:3000/api/sys/users/$userId"
$response.Content | ConvertFrom-Json
```

### 使用浏览器

直接访问：
- Swagger UI：http://localhost:3000/swagger-ui（配置启用时，推荐）
- 系统用户 API：http://localhost:3000/api/sys/users/{id}（需要替换 {id} 为雪花 ID）
- 系统角色 API：http://localhost:3000/api/sys/roles/{id}（需要替换 {id} 为雪花 ID）

### 使用 Postman 或 Insomnia

1. 导入以下端点：
   - `POST http://localhost:3000/api/sys/users`
   - `GET http://localhost:3000/api/sys/users/:id`
   - `GET http://localhost:3000/api/sys/roles`
   - `POST http://localhost:3000/api/sys/roles`

2. 对于 POST 创建用户，设置 Body 为 JSON：
```json
{
  "username": "testuser",
  "email": "test@example.com",
  "password": "123456"
}
```

---

## 🔍 验证服务运行状态

### 检查日志输出

服务启动后，你应该看到类似以下的日志：

```
日志系统初始化完成
配置加载成功
数据库连接池初始化成功
缓存服务初始化成功
雪花ID生成器初始化成功: machine_id=37
服务器启动在: 0.0.0.0:3000
```

**启动流程说明**：
1. **日志系统初始化**：最先初始化，确保后续日志可以输出
2. **配置加载**：从 `config/app.toml` 或环境变量加载配置
3. **数据库连接池初始化**：初始化 PostgreSQL 连接池
4. **缓存服务初始化**：初始化 Redis 连接和本地缓存
5. **雪花ID生成器初始化**：初始化全局雪花ID生成器（基于 ferroid 库）
6. **HTTP服务器启动**：启动 Axum HTTP 服务器，监听指定端口

### 检查端口占用

```powershell
# Windows
netstat -ano | findstr :3000

# 或者使用 PowerShell
Get-NetTCPConnection -LocalPort 3000
```

### 常见问题排查

#### 1. 数据库连接失败

**错误信息**：
```
error connecting to database: connection refused
```

**解决方案**：
- 检查 PostgreSQL 是否运行：`docker ps` 或 `Get-Service postgresql*`
- 检查端口是否正确：默认 5432
- 检查用户名密码是否正确
- 检查数据库是否存在：`psql -U postgres -l`

#### 2. Redis 连接失败

**错误信息**：
```
Redis connection error
```

**解决方案**：
- 检查 Redis 是否运行：`docker ps` 或 `redis-cli ping`
- 检查端口是否正确：默认 6379
- 如果使用 Docker，确保容器正在运行

#### 3. 端口被占用

**错误信息**：
```
Address already in use
```

**解决方案**：
- 修改 `api-host/config/app.toml` 中的端口号
- 或者停止占用端口的其他服务

#### 4. 配置文件找不到

**错误信息**：
```
config file not found
```

**解决方案**：
- 确保在 `Rust-Api` 目录下运行
- 检查 `api-host/config/app.toml` 文件是否存在
- 或者使用环境变量覆盖配置

---

## 📝 环境变量配置（可选）

你可以使用环境变量覆盖配置文件设置：

```powershell
# 设置数据库连接
$env:DATABASE__MASTER_URL = "postgresql://postgres:postgres@localhost:5432/rust_api"

# 设置 Redis 连接
$env:REDIS__URL = "redis://localhost:6379"

# 设置服务器端口
$env:SERVER__PORT = "3000"

# 然后运行
cargo run --bin api-host
```

---

## 🎯 下一步

服务成功启动后，你可以：

1. **查看 API 文档**：访问 http://localhost:3000/swagger-ui（如果配置了 Swagger）
2. **测试各个端点**：使用上面的测试方法
3. **查看日志**：观察控制台输出的日志信息
4. **开发新功能**：参考项目结构添加新的业务模块

## 📝 重要说明

### 数据库迁移（小白必读）

项目使用 Diesel 的 **Migration First** 模式，**不会自动创建表**。**第一次启动前必须**：

1. **先启动 PostgreSQL、Redis**（Docker 或本机均可）
2. **设置数据库连接并运行迁移**：
   ```powershell
   # Windows PowerShell（在 Rust-Api 目录下）
   $env:DATABASE_URL="postgresql://postgres:postgres@localhost:5432/rust_api"
   diesel migration run
   ```
3. **再运行** `cargo run --bin api-host`

若未执行迁移直接启动，会因表不存在而报错。详见 [migrations/README.md](../migrations/README.md)。

### 雪花ID生成器

- 项目统一使用**雪花ID（i64）**作为实体主键
- 启动时会自动初始化雪花ID生成器
- 不同服务器实例应配置不同的 `machine_id` 或 `datacenter_id`，确保ID唯一性
- 更多配置说明请参考 [CONFIGURATION(配置管理说明).md](./CONFIGURATION(配置管理说明).md)

---

## 💡 提示

- **开发模式**：使用 `cargo run --bin api-host` 会自动重新编译更改
- **发布模式**：使用 `cargo build --release` 构建优化版本
- **日志级别**：修改 `app.toml` 中的 `logging.level` 可以调整日志详细程度
- **热重载**：可以使用 `cargo watch` 实现代码变更自动重启：
  ```powershell
  cargo install cargo-watch
  cargo watch -x "run --bin api-host"
  ```
