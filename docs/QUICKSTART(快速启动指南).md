# Rust-Api 快速启动指南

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
# 检查 PostgreSQL 是否就绪
docker exec postgres pg_isready

# 检查 Redis 是否就绪
docker exec redis redis-cli ping
```

#### 3. 运行后端服务

```powershell
cd Rust-Api
cargo run --bin api-host
```

#### 4. 测试 API

打开新的终端窗口，运行：

```powershell
# 健康检查
curl http://localhost:3000/health

# 或者使用 PowerShell 的 Invoke-WebRequest
Invoke-WebRequest -Uri http://localhost:3000/health -Method GET | Select-Object -ExpandProperty Content

# 创建用户（示例）
Invoke-WebRequest -Uri http://localhost:3000/api/users -Method POST -ContentType "application/json" -Body '{"username":"test","email":"test@example.com","password":"123456"}' | Select-Object -ExpandProperty Content

# 获取用户信息（需要替换 {id} 为实际的 UUID）
Invoke-WebRequest -Uri http://localhost:3000/api/users/{id} -Method GET | Select-Object -ExpandProperty Content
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

编辑 `api-host/config/app.toml`，确保数据库连接信息正确：

```toml
[database]
master_url = "postgresql://postgres:你的密码@localhost:5432/rust_api"
```

#### 5. 运行服务

```powershell
cd Rust-Api
cargo run --bin api-host
```

---

## 🧪 测试 API 端点

### 使用 curl（如果已安装）

```bash
# 健康检查
curl http://localhost:3000/health

# 创建用户
curl -X POST http://localhost:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","email":"test@example.com","password":"123456"}'

# 获取用户（替换 {uuid} 为实际的用户ID）
curl http://localhost:3000/api/users/{uuid}
```

### 使用 PowerShell

```powershell
# 健康检查
$response = Invoke-WebRequest -Uri http://localhost:3000/health
$response.Content

# 创建用户
$body = @{
    username = "testuser"
    email = "test@example.com"
    password = "123456"
} | ConvertTo-Json

$response = Invoke-WebRequest -Uri http://localhost:3000/api/users `
    -Method POST `
    -ContentType "application/json" `
    -Body $body
$response.Content | ConvertFrom-Json

# 获取用户（需要先获取用户ID）
$userId = "替换为实际的UUID"
$response = Invoke-WebRequest -Uri "http://localhost:3000/api/users/$userId"
$response.Content | ConvertFrom-Json
```

### 使用浏览器

直接访问：
- 健康检查：http://localhost:3000/health
- 用户API：http://localhost:3000/api/users/{id}（需要替换 {id}）

### 使用 Postman 或 Insomnia

1. 导入以下端点：
   - `GET http://localhost:3000/health`
   - `POST http://localhost:3000/api/users`
   - `GET http://localhost:3000/api/users/:id`

2. 对于 POST 请求，设置 Body 为 JSON：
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
配置加载成功: AppConfig { ... }
数据库连接池初始化成功
缓存服务初始化成功
服务器启动在: 0.0.0.0:3000
```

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

1. **查看 API 文档**：访问 http://localhost:3000/docs（如果配置了 Swagger）
2. **测试各个端点**：使用上面的测试方法
3. **查看日志**：观察控制台输出的日志信息
4. **开发新功能**：参考项目结构添加新的业务模块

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
