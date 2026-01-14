# Rust 通用系统后端架构

基于《Rust 通用系统后端架构设计大纲及解释.md》文档实现的Rust后端系统架构。

## 📖 快速导航

- **[快速启动指南](QUICKSTART(快速启动指南).md)** - 详细的运行步骤和测试方法
- **[项目结构文档](PROJECT_STRUCTURE(项目结构).md)** - 详细的模块结构和职责说明
- **[架构分析文档](ARCHITECTURE_ANALYSIS(架构分析与依赖关系).md)** - 依赖关系和作用关系详细分析
- **[依赖关系图](DEPENDENCY_GRAPH(依赖关系图).md)** - 图形化的依赖关系展示
- **[开发指南](DEVELOPMENT_GUIDE(开发指导).md)** - 完整的开发流程和最佳实践
- **[配置说明](CONFIGURATION(配置管理说明).md)** - 配置管理和环境变量使用
- **[项目梳理总结](PROJECT_REVIEW(项目梳理总结).md)** - 项目梳理和文档补充总结
- **[宏使用示例](api-host/src/routes/MACROS_EXAMPLES(路由宏使用示例).md)** - 路由宏的使用方法和完整示例
- [项目结构](#项目结构) - 了解项目目录结构
- [快速开始](#快速开始) - 安装依赖和运行项目
- [API端点](#api端点) - 查看可用的 API 接口

## 项目结构

```
Rust-Api/
├── Cargo.toml              # 工作空间配置
├── README.md
├── api-host/               # API入口项目
│   ├── Cargo.toml
│   ├── config/
│   │   └── app.toml        # 应用配置文件
│   └── src/
│       ├── main.rs         # 程序入口
│       ├── app.rs          # 应用组装
│       ├── openapi.rs      # OpenAPI文档定义
│       ├── routes/         # 路由模块
│       │   ├── health.rs   # 健康检查
│       │   ├── user.rs     # 用户路由
│       │   └── order.rs    # 订单路由
│       └── middleware/     # 中间件模块
│           └── auth.rs    # 认证中间件
├── infrastructure/         # 基础设施层
│   ├── Cargo.toml
│   └── src/
│       ├── config.rs          # 配置管理
│       ├── logging.rs         # 日志初始化
│       ├── database.rs        # 数据库连接池
│       ├── cache.rs           # 多级缓存服务
│       ├── crypto.rs          # 密码服务实现
│       ├── http_client.rs     # HTTP客户端
│       └── repository_impl.rs # Repository实现
├── domain/                 # 领域模型层
│   ├── Cargo.toml
│   └── src/
│       ├── user.rs
│       ├── order.rs
│       └── events.rs
├── application/            # 应用服务层
│   ├── Cargo.toml
│   └── src/
│       ├── user_service.rs    # 用户服务
│       ├── order_service.rs    # 订单服务
│       └── repository.rs       # Repository接口定义
└── shared/                 # 共享代码
    ├── Cargo.toml
    └── src/
        ├── error.rs        # 统一错误类型
        ├── types.rs        # 共享类型定义
        ├── result.rs       # API响应格式
        └── crypto.rs       # 密码服务接口
```

## 架构特点

- ✅ **模块化设计**：清晰的层次结构，职责分离
- ✅ **类型安全**：充分利用Rust类型系统
- ✅ **异步优先**：基于Tokio异步运行时
- ✅ **高性能**：零成本抽象，无GC
- ✅ **可扩展**：支持业务模块快速接入

## 快速开始

### 前置要求

#### 必需依赖

- **Rust 1.75+**：Rust 编程语言和工具链
- **PostgreSQL**：数据库服务器
- **Redis**：缓存服务器

#### 系统构建工具（必需）

项目使用了 `native-tls` 特性，需要系统级的构建工具：

**Windows:**
- **CMake**：用于构建 TLS 库（aws-lc-sys）
  ```powershell
  # 方法1: 使用 winget 安装
  winget install Kitware.CMake

  # 方法2: 使用 Chocolatey
  choco install cmake

  # 方法3: 使用 Scoop
  scoop install cmake

  # 方法4: 下载安装包
  # 访问 https://cmake.org/download/ 下载并安装
  ```
- **Microsoft C++ Build Tools** 或 **Visual Studio**（包含 MSVC 编译器）
  ```powershell
  # 安装 Visual Studio Build Tools
  winget install Microsoft.VisualStudio.2022.BuildTools
  
  # 或安装 Visual Studio Community（包含完整 IDE）
  winget install Microsoft.VisualStudio.2022.Community
  ```
  > **注意**：安装时必须勾选"使用 C++ 的桌面开发"工作负载

**Linux (Ubuntu/Debian):**
```bash
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    cmake \
    pkg-config \
    libssl-dev \
    libpq-dev
```

**Linux (Fedora):**
```bash
sudo dnf install \
    gcc \
    gcc-c++ \
    cmake \
    pkg-config \
    openssl-devel \
    postgresql-devel
```

**macOS:**
```bash
# 安装 Xcode Command Line Tools
xcode-select --install

# 使用 Homebrew 安装其他依赖
brew install cmake openssl pkg-config postgresql
```

#### 替代方案：使用 rustls（避免 cmake 依赖）

如果不想安装 cmake，可以修改 `Cargo.toml` 使用 `rustls` 替代 `native-tls`：

```toml
# 修改 reqwest 配置
reqwest = { version = "0.13.1", features = ["json", "rustls-tls"], default-features = false }

# 修改 sqlx 配置
sqlx = { version = "0.7", features = ["postgres", "runtime-tokio-rustls", "chrono", "uuid"] }
sea-orm = { version = "0.12", features = ["sqlx-postgres", "runtime-tokio-rustls", "macros"] }
```

### 安装依赖

```bash
# 1. 安装Rust（如果还没有）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env  # Linux/macOS
# Windows: 重启命令行或手动添加到 PATH

# 2. 验证安装
rustc --version
cargo --version
cmake --version  # 验证 cmake 已安装（如果使用 native-tls）

# 3. 克隆项目
cd Rust-Api

# 4. 构建项目
cargo build
```

### 常见构建问题

#### 问题1: 缺少 cmake

**错误信息**：
```
error: failed to run custom build command for `aws-lc-sys v0.35.0`
Missing dependency: cmake
```

**解决方案**：
- Windows: 安装 CMake（见上方安装说明）
- Linux: `sudo apt-get install cmake` 或 `sudo dnf install cmake`
- macOS: `brew install cmake`

#### 问题2: 缺少 C++ 编译器

**错误信息**：
```
error: linker `link.exe` not found
```

**解决方案**：
- Windows: 安装 Visual Studio Build Tools（见上方安装说明）
- Linux: `sudo apt-get install build-essential`
- macOS: `xcode-select --install`

#### 问题3: 缺少 OpenSSL 开发库

**错误信息**：
```
error: failed to run custom build command for `openssl-sys`
```

**解决方案**：
- Linux: `sudo apt-get install libssl-dev` 或 `sudo dnf install openssl-devel`
- macOS: `brew install openssl`
- Windows: 通常不需要（使用系统自带的 schannel）

### 配置

配置文件已存在于 `api-host/config/app.toml`，默认配置如下：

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

如需修改配置，请编辑 `api-host/config/app.toml` 文件。

### 启动依赖服务

在运行应用之前，需要先启动 PostgreSQL 和 Redis 服务。

#### 方式一：使用 Docker Compose（推荐）

项目已包含 `docker-compose.yml` 文件，可以快速启动数据库和 Redis：

```powershell
# Windows PowerShell
cd Rust-Api
docker-compose up -d

# Linux/macOS
cd Rust-Api
docker-compose up -d
```

这将启动：
- PostgreSQL（端口 5432）
- Redis（端口 6379）

#### 方式二：手动安装

**Windows:**
```powershell
# 安装 PostgreSQL
winget install PostgreSQL.PostgreSQL

# 安装 Redis（或使用 Docker）
docker run -d --name redis -p 6379:6379 redis:7-alpine
```

**Linux (Ubuntu/Debian):**
```bash
sudo apt-get update
sudo apt-get install -y postgresql redis-server
sudo systemctl start postgresql redis
```

**macOS:**
```bash
brew install postgresql redis
brew services start postgresql redis
```

创建数据库：
```bash
# 使用 psql
psql -U postgres
CREATE DATABASE rust_api;
\q
```

### 运行

#### 开发模式

```bash
# 确保数据库和 Redis 已启动
cd Rust-Api
cargo run --bin api-host
```

服务启动后，你应该看到类似输出：
```
配置加载成功: AppConfig { ... }
数据库连接池初始化成功
缓存服务初始化成功
服务器启动在: 0.0.0.0:3000
```

#### 发布模式

```bash
# 构建发布版本
cargo build --release

# 运行
# Windows
.\target\release\api-host.exe

# Linux/macOS
./target/release/api-host
```

### 测试 API

服务启动后，可以通过以下方式测试：

#### 1. 健康检查

```powershell
# PowerShell
Invoke-WebRequest -Uri http://localhost:3000/health

# 或使用浏览器访问
# http://localhost:3000/health
```

```bash
# curl
curl http://localhost:3000/health
```

#### 2. 使用测试脚本

项目包含 `test-api.ps1` 脚本（Windows PowerShell）：

```powershell
cd Rust-Api
.\test-api.ps1
```

#### 3. 创建用户示例

```powershell
# PowerShell
$body = @{
    username = "testuser"
    email = "test@example.com"
    password = "123456"
} | ConvertTo-Json

Invoke-WebRequest -Uri http://localhost:3000/api/users `
    -Method POST `
    -ContentType "application/json" `
    -Body $body
```

```bash
# curl
curl -X POST http://localhost:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","email":"test@example.com","password":"123456"}'
```

### 详细运行指南

更多详细的运行说明、故障排查和测试方法，请参考：
- **[QUICKSTART(快速启动指南).md](QUICKSTART(快速启动指南).md)** - 快速启动详细指南

### 单元测试

```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test --package shared
```

## API端点

### 基础端点
- `GET /health` - 健康检查

### 用户管理
- `POST /api/users` - 创建用户
- `GET /api/users/{id}` - 获取用户信息

### 订单管理
- `POST /api/orders` - 创建订单
- `GET /api/orders/{id}` - 获取订单信息

### API文档
- `GET /swagger-ui` - Swagger UI 文档界面（需在配置中启用）
- `GET /api-docs/openapi.json` - OpenAPI JSON 规范

> **注意**：Swagger UI 默认在开发环境启用，生产环境建议禁用。配置方法见 [CONFIGURATION(配置管理说明).md](CONFIGURATION(配置管理说明).md)

## 开发指南

### 添加新业务模块

1. 在 `domain` 模块中定义领域模型
2. 在 `application` 模块中实现服务层
3. 在 `api-host` 模块中添加路由和处理器

### 错误处理

使用 `shared::AppError` 统一错误类型，通过 `Result<T>` 传播错误。

### 日志

使用 `tracing` 宏记录日志：

```rust
use tracing::{info, error, debug};

info!("处理请求");
error!(error = ?e, "操作失败");
```

## 发布与部署

### 发布构建（Release Build）

#### 优化构建

```bash
# 标准发布构建
cargo build --release

# 优化构建（启用 LTO 和更多优化）
RUSTFLAGS="-C target-cpu=native -C link-arg=-s" cargo build --release

# 或者修改 Cargo.toml 添加优化配置
```

在 `Cargo.toml` 中添加优化配置：

```toml
[profile.release]
opt-level = 3           # 最大优化级别
lto = true              # 链接时优化
codegen-units = 1       # 单个代码生成单元，更好的优化
strip = true            # 移除调试符号（减小二进制大小）
panic = "abort"         # 直接终止而不是展开（减小二进制大小）
```

#### 构建产物

构建完成后，二进制文件位于：
- Linux/macOS: `target/release/api-host`
- Windows: `target/release/api-host.exe`

#### 检查二进制大小

```bash
# Linux/macOS
ls -lh target/release/api-host

# Windows
dir target\release\api-host.exe
```

### 本地部署

#### 1. 准备配置文件

创建生产环境配置文件 `api-host/config/production.toml`：

```toml
[database]
master_url = "postgresql://user:password@localhost:5432/rust_api"
max_connections = 100
min_connections = 10
acquire_timeout_secs = 30
idle_timeout_secs = 600

[redis]
url = "redis://localhost:6379"
max_connections = 50
connection_timeout_secs = 5

[server]
host = "0.0.0.0"
port = 8080
workers = 4  # 工作线程数（建议设置为 CPU 核心数）

[logging]
level = "info"
format = "json"
file_path = "/var/log/rust-api/app.log"
max_file_size_mb = 100
max_files = 10
```

#### 2. 设置环境变量

```bash
# Linux/macOS
export RUST_LOG=info
export CONFIG_PATH=/path/to/config/production.toml

# Windows
set RUST_LOG=info
set CONFIG_PATH=C:\path\to\config\production.toml
```

#### 3. 运行应用

```bash
# 直接运行
./target/release/api-host

# 后台运行（Linux/macOS）
nohup ./target/release/api-host > /var/log/rust-api/stdout.log 2>&1 &

# 使用 screen（Linux）
screen -S rust-api
./target/release/api-host
# 按 Ctrl+A 然后 D 退出 screen

# 使用 tmux（Linux）
tmux new -s rust-api
./target/release/api-host
# 按 Ctrl+B 然后 D 退出 tmux
```

### Docker 部署

#### 1. 创建 Dockerfile

创建 `Dockerfile`：

```dockerfile
# 构建阶段
FROM rust:1.75-slim as builder

WORKDIR /app

# 安装构建依赖
RUN apt-get update && apt-get install -y \
    cmake \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# 复制依赖文件
COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY domain ./domain
COPY application ./application
COPY infrastructure ./infrastructure
COPY api-host ./api-host

# 构建发布版本
RUN cargo build --release

# 运行阶段
FROM debian:bookworm-slim

WORKDIR /app

# 安装运行时依赖
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

# 从构建阶段复制二进制文件
COPY --from=builder /app/target/release/api-host /usr/local/bin/api-host

# 复制配置文件
COPY api-host/config /app/config

# 暴露端口
EXPOSE 8080

# 设置环境变量
ENV RUST_LOG=info
ENV CONFIG_PATH=/app/config/production.toml

# 运行应用
CMD ["api-host"]
```

#### 2. 创建 docker-compose.yml

创建 `docker-compose.yml`：

```yaml
version: '3.8'

services:
  api:
    build:
      context: .
      dockerfile: Dockerfile
    ports:
      - "8080:8080"
    environment:
      - RUST_LOG=info
      - CONFIG_PATH=/app/config/production.toml
    volumes:
      - ./api-host/config:/app/config:ro
      - ./logs:/var/log/rust-api
    depends_on:
      - postgres
      - redis
    restart: unless-stopped
    networks:
      - rust-api-network

  postgres:
    image: postgres:16-alpine
    environment:
      POSTGRES_DB: rust_api
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres
    volumes:
      - postgres_data:/var/lib/postgresql/data
    ports:
      - "5432:5432"
    networks:
      - rust-api-network
    restart: unless-stopped

  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"
    volumes:
      - redis_data:/data
    networks:
      - rust-api-network
    restart: unless-stopped
    command: redis-server --appendonly yes

volumes:
  postgres_data:
  redis_data:

networks:
  rust-api-network:
    driver: bridge
```

#### 3. 构建和运行

```bash
# 构建镜像
docker build -t rust-api:latest .

# 使用 docker-compose
docker-compose up -d

# 查看日志
docker-compose logs -f api

# 停止服务
docker-compose down

# 停止并删除数据卷
docker-compose down -v
```

### 生产环境部署

#### Linux 系统服务（systemd）

创建 systemd 服务文件 `/etc/systemd/system/rust-api.service`：

```ini
[Unit]
Description=Rust API Service
After=network.target postgresql.service redis.service
Requires=postgresql.service redis.service

[Service]
Type=simple
User=rust-api
Group=rust-api
WorkingDirectory=/opt/rust-api
ExecStart=/opt/rust-api/api-host
Restart=always
RestartSec=10
StandardOutput=journal
StandardError=journal
SyslogIdentifier=rust-api

# 环境变量
Environment="RUST_LOG=info"
Environment="CONFIG_PATH=/opt/rust-api/config/production.toml"

# 安全设置
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/log/rust-api

# 资源限制
LimitNOFILE=65536
LimitNPROC=4096

[Install]
WantedBy=multi-user.target
```

部署步骤：

```bash
# 1. 创建用户和目录
sudo useradd -r -s /bin/false rust-api
sudo mkdir -p /opt/rust-api/{config,logs}
sudo chown -R rust-api:rust-api /opt/rust-api

# 2. 复制文件
sudo cp target/release/api-host /opt/rust-api/
sudo cp api-host/config/production.toml /opt/rust-api/config/
sudo chmod +x /opt/rust-api/api-host

# 3. 创建服务文件
sudo cp rust-api.service /etc/systemd/system/

# 4. 重新加载 systemd
sudo systemctl daemon-reload

# 5. 启动服务
sudo systemctl start rust-api

# 6. 设置开机自启
sudo systemctl enable rust-api

# 7. 查看状态
sudo systemctl status rust-api

# 8. 查看日志
sudo journalctl -u rust-api -f
```

#### Windows 服务

使用 NSSM (Non-Sucking Service Manager) 将应用注册为 Windows 服务：

```powershell
# 1. 下载 NSSM
# 访问 https://nssm.cc/download

# 2. 解压并添加到 PATH

# 3. 安装服务
nssm install RustApiService "C:\path\to\api-host.exe"

# 4. 配置服务
nssm set RustApiService AppDirectory "C:\path\to\app"
nssm set RustApiService AppParameters ""
nssm set RustApiService AppEnvironmentExtra "RUST_LOG=info" "CONFIG_PATH=C:\path\to\config\production.toml"
nssm set RustApiService DisplayName "Rust API Service"
nssm set RustApiService Description "Rust通用系统后端API服务"
nssm set RustApiService Start SERVICE_AUTO_START

# 5. 启动服务
nssm start RustApiService

# 6. 停止服务
nssm stop RustApiService

# 7. 删除服务
nssm remove RustApiService confirm
```

#### 使用 Nginx 反向代理

创建 Nginx 配置 `/etc/nginx/sites-available/rust-api`：

```nginx
upstream rust_api {
    least_conn;
    server 127.0.0.1:8080 max_fails=3 fail_timeout=30s;
    # 如果有多个实例，可以添加更多服务器
    # server 127.0.0.1:8081 max_fails=3 fail_timeout=30s;
}

server {
    listen 80;
    server_name api.example.com;

    # 重定向到 HTTPS
    return 301 https://$server_name$request_uri;
}

server {
    listen 443 ssl http2;
    server_name api.example.com;

    # SSL 证书配置
    ssl_certificate /etc/letsencrypt/live/api.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/api.example.com/privkey.pem;
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_ciphers HIGH:!aNULL:!MD5;
    ssl_prefer_server_ciphers on;

    # 日志
    access_log /var/log/nginx/rust-api-access.log;
    error_log /var/log/nginx/rust-api-error.log;

    # 客户端请求体大小限制
    client_max_body_size 10M;

    # 超时设置
    proxy_connect_timeout 60s;
    proxy_send_timeout 60s;
    proxy_read_timeout 60s;

    # 代理设置
    location / {
        proxy_pass http://rust_api;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        
        # WebSocket 支持（如果需要）
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
    }

    # 健康检查端点
    location /health {
        proxy_pass http://rust_api/health;
        access_log off;
    }
}
```

启用配置：

```bash
sudo ln -s /etc/nginx/sites-available/rust-api /etc/nginx/sites-enabled/
sudo nginx -t
sudo systemctl reload nginx
```

### 配置管理

#### 环境变量配置

应用支持通过环境变量覆盖配置：

```bash
# 数据库配置
export DATABASE__MASTER_URL="postgresql://user:pass@host:5432/db"
export DATABASE__MAX_CONNECTIONS=100

# Redis 配置
export REDIS__URL="redis://host:6379"
export REDIS__MAX_CONNECTIONS=50

# 服务器配置
export SERVER__HOST="0.0.0.0"
export SERVER__PORT=8080

# 日志配置
export LOGGING__LEVEL="info"
export LOGGING__FORMAT="json"
```

#### 多环境配置

创建不同环境的配置文件：

```bash
api-host/config/
├── development.toml   # 开发环境
├── staging.toml       # 预发布环境
└── production.toml    # 生产环境
```

通过环境变量选择配置：

```bash
export CONFIG_ENV=production  # 或 development, staging
```

### 监控和日志

#### 日志管理

应用使用 `tracing` 进行结构化日志记录：

```bash
# 查看实时日志（systemd）
sudo journalctl -u rust-api -f

# 查看最近的日志
sudo journalctl -u rust-api -n 100

# 按时间范围查看
sudo journalctl -u rust-api --since "2024-01-01" --until "2024-01-02"

# 查看错误日志
sudo journalctl -u rust-api -p err
```

#### 健康检查

应用提供健康检查端点：

```bash
# 检查服务状态
curl http://localhost:8080/health

# 使用 Nginx 健康检查
curl https://api.example.com/health
```

#### 性能监控

建议使用以下工具进行监控：

1. **Prometheus + Grafana**
   - 指标收集和可视化
   - 需要添加 metrics 端点

2. **ELK Stack (Elasticsearch, Logstash, Kibana)**
   - 日志聚合和分析

3. **Sentry**
   - 错误追踪和监控

### 性能优化建议

#### 1. 应用层优化

- **连接池配置**：根据实际负载调整数据库和 Redis 连接池大小
- **工作线程数**：设置为 CPU 核心数
- **缓存策略**：合理使用多级缓存，设置合适的 TTL

#### 2. 系统层优化

```bash
# 增加文件描述符限制
echo "* soft nofile 65536" | sudo tee -a /etc/security/limits.conf
echo "* hard nofile 65536" | sudo tee -a /etc/security/limits.conf

# 调整 TCP 参数
sudo sysctl -w net.core.somaxconn=1024
sudo sysctl -w net.ipv4.tcp_max_syn_backlog=2048
sudo sysctl -w net.ipv4.ip_local_port_range="10000 65535"
```

#### 3. 数据库优化

- 创建适当的索引
- 使用连接池
- 定期执行 `VACUUM ANALYZE`
- 监控慢查询

#### 4. Redis 优化

- 配置持久化策略（AOF 或 RDB）
- 设置合理的内存限制
- 使用 Redis Cluster 进行高可用

### 备份和恢复

#### 数据库备份

```bash
# PostgreSQL 备份
pg_dump -h localhost -U postgres -d rust_api > backup_$(date +%Y%m%d).sql

# 恢复
psql -h localhost -U postgres -d rust_api < backup_20240101.sql
```

#### Redis 备份

```bash
# Redis 备份（如果启用了 RDB）
cp /var/lib/redis/dump.rdb backup_$(date +%Y%m%d).rdb

# 或使用 Redis 命令
redis-cli BGSAVE
```

### 故障排查

#### 常见问题

1. **服务无法启动**
   ```bash
   # 检查日志
   sudo journalctl -u rust-api -n 50
   
   # 检查端口占用
   sudo netstat -tlnp | grep 8080
   
   # 检查配置文件
   ./api-host --check-config
   ```

2. **数据库连接失败**
   ```bash
   # 测试数据库连接
   psql -h localhost -U postgres -d rust_api
   
   # 检查连接池配置
   # 查看应用日志中的连接错误
   ```

3. **Redis 连接失败**
   ```bash
   # 测试 Redis 连接
   redis-cli ping
   
   # 检查 Redis 配置
   redis-cli CONFIG GET "*"
   ```

4. **性能问题**
   ```bash
   # 查看系统资源
   htop
   
   # 查看应用指标
   curl http://localhost:8080/metrics  # 如果实现了 metrics 端点
   
   # 分析慢查询（PostgreSQL）
   # 启用 log_min_duration_statement
   ```

## 性能优化

- 使用多级缓存（本地缓存 + Redis）
- 数据库读写分离
- 异步I/O操作
- 零拷贝技术

## 依赖说明

### 系统级依赖

本项目使用了以下需要系统级依赖的库：

| 依赖库 | 系统工具需求 | 说明 |
|--------|------------|------|
| `reqwest` (native-tls) | CMake, C++ 编译器 | HTTP 客户端，默认使用 native-tls |
| `sqlx` (native-tls) | OpenSSL 开发库 | 数据库驱动，使用 native-tls 进行 TLS 连接 |
| `aws-lc-sys` | CMake | TLS 库的底层实现 |

### 避免系统依赖的方案

如果不想安装系统构建工具，可以使用纯 Rust 实现的替代方案：

1. **使用 rustls 替代 native-tls**
   - 修改 `Cargo.toml` 中的特性配置（见上方"替代方案"）
   - 优点：无需系统构建工具，纯 Rust 实现
   - 缺点：可能在某些场景下性能略低于 native-tls

2. **使用预编译的二进制**
   - 使用 Docker 容器构建
   - 使用 CI/CD 预编译的二进制文件

### 数据库迁移工具

如果需要使用 sqlx 的迁移功能，需要安装 `sqlx-cli`：

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

**注意**：sqlx-cli 也需要系统依赖（PostgreSQL 客户端库）：
- Linux: `sudo apt-get install libpq-dev` 或 `sudo dnf install postgresql-devel`
- macOS: `brew install postgresql`
- Windows: 通常不需要（使用预编译的二进制）

## 完整的系统依赖清单

### Windows

| 工具 | 用途 | 安装方法 |
|------|------|---------|
| CMake | 构建 aws-lc-sys | `winget install Kitware.CMake` |
| Visual Studio Build Tools | C++ 编译器 | `winget install Microsoft.VisualStudio.2022.BuildTools` |
| PostgreSQL | 数据库服务器 | `winget install PostgreSQL.PostgreSQL` |
| Redis | 缓存服务器 | `winget install Redis.Redis` |

### Linux (Ubuntu/Debian)

```bash
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    cmake \
    pkg-config \
    libssl-dev \
    libpq-dev \
    postgresql-server-dev-all \
    redis-server
```

### Linux (Fedora)

```bash
sudo dnf install \
    gcc \
    gcc-c++ \
    cmake \
    pkg-config \
    openssl-devel \
    postgresql-devel \
    postgresql-server \
    redis
```

### macOS

```bash
# 安装 Xcode Command Line Tools
xcode-select --install

# 使用 Homebrew 安装
brew install cmake openssl pkg-config postgresql redis
```

## 许可证

MIT
