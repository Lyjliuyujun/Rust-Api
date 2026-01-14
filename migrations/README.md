# 数据库迁移

本项目使用sqlx进行数据库迁移管理。

## 创建迁移

```bash
# 安装sqlx-cli
cargo install sqlx-cli

# 创建迁移文件
sqlx migrate add create_users_table
sqlx migrate add create_orders_table
```

## 运行迁移

```bash
# 开发环境
DATABASE_URL=postgresql://postgres:postgres@localhost:5432/rust_api sqlx migrate run

# 回滚迁移
DATABASE_URL=postgresql://postgres:postgres@localhost:5432/rust_api sqlx migrate revert
```

## 迁移文件示例

迁移文件应放在 `migrations/` 目录下，命名格式：`YYYYMMDDHHMMSS_description.sql`

### 示例：创建用户表

```sql
-- migrations/20250101000000_create_users_table.sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_users_username ON users(username);
CREATE INDEX idx_users_email ON users(email);
```

### 示例：创建订单表

```sql
-- migrations/20250101000001_create_orders_table.sql
CREATE TABLE orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    status VARCHAR(50) NOT NULL DEFAULT 'draft',
    total_amount DECIMAL(10, 2) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_orders_user_id ON orders(user_id);
CREATE INDEX idx_orders_status ON orders(status);
```
