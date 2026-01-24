# 数据库迁移

本项目使用 Diesel 的迁移机制进行数据库迁移管理。

## 安装 Diesel CLI

```bash
# 安装 diesel-cli（仅支持 PostgreSQL）
cargo install diesel_cli --no-default-features --features postgres
```

## 创建迁移

```bash
# 创建新的迁移文件
diesel migration generate <migration_name>

# 示例
diesel migration generate create_sys_user_table
diesel migration generate create_sys_role_table
```

## 运行迁移

### 开发环境

```bash
# 设置数据库连接URL（Windows PowerShell）
$env:DATABASE_URL="postgresql://postgres:postgres@localhost:5432/rust_api"

# 运行所有待执行的迁移
diesel migration run

# 回滚最后一次迁移
diesel migration revert
```

### 生产环境

```bash
# 使用环境变量或配置文件中的数据库URL
DATABASE_URL=postgresql://user:password@host:5432/database diesel migration run
```

## 迁移文件结构

迁移文件应放在 `migrations/` 目录下，每个迁移包含两个文件：
- `up.sql` - 执行迁移的SQL
- `down.sql` - 回滚迁移的SQL

目录命名格式：`YYYYMMDDHHMMSS_description`

## 现有迁移文件

### 1. sys_user 表（20250101000000_create_sys_user_table）

创建系统用户表，包含以下特性：
- 雪花ID主键
- 完整的审计字段（创建人、创建时间、更新人、更新时间）
- 乐观锁版本号
- 逻辑删除标记
- 用户基本信息（用户名、密码、姓名、手机、邮箱等）
- 唯一索引：用户名（`idx_sys_user_01`）
- 普通索引：组织ID、邮箱、手机号、逻辑删除标记

### 2. sys_role 表（20250101000001_create_sys_role_table）

创建系统角色表，包含以下特性：
- 雪花ID主键
- 完整的审计字段（创建人、创建时间、更新人、更新时间）
- 乐观锁版本号
- 逻辑删除标记
- 角色基本信息（编码、名称、描述、排序）
- 唯一索引：角色编码+角色名称（`idx_sys_role_01`）
- 唯一索引：角色编码（`idx_sys_role_code`）
- 普通索引：逻辑删除标记、排序索引

## 迁移文件示例

### 创建表结构

```sql
-- migrations/20250101000000_create_sys_user_table/up.sql
CREATE TABLE sys_user (
    id BIGINT PRIMARY KEY,
    username VARCHAR(60) NOT NULL,
    -- ... 其他字段
);

CREATE UNIQUE INDEX idx_sys_user_01 ON sys_user(username) WHERE is_deleted = false;
```

### 回滚表结构

```sql
-- migrations/20250101000000_create_sys_user_table/down.sql
DROP INDEX IF EXISTS idx_sys_user_01;
DROP TABLE IF EXISTS sys_user;
```

## 注意事项

1. **迁移顺序**：迁移文件按时间戳顺序执行，确保依赖关系正确
2. **幂等性**：`up.sql` 和 `down.sql` 应该可以安全地多次执行
3. **数据备份**：在生产环境执行迁移前，请先备份数据库
4. **测试**：在开发环境充分测试迁移和回滚操作
5. **雪花ID**：本项目使用雪花ID作为主键，不需要数据库自增序列
