-- 创建系统角色表
CREATE TABLE sys_role (
    id BIGINT PRIMARY KEY,
    created_user_id BIGINT,
    created_user_name VARCHAR(50),
    created_time TIMESTAMPTZ,
    version BIGINT NOT NULL DEFAULT 1,
    is_deleted BOOLEAN NOT NULL DEFAULT false,
    owner_id BIGINT,
    owner_org_id BIGINT,
    updated_user_id BIGINT,
    updated_user_name VARCHAR(50),
    updated_time TIMESTAMPTZ,
    code VARCHAR(255) NOT NULL,
    title VARCHAR(255) NOT NULL,
    description TEXT,
    order_index INTEGER
);

-- 创建唯一索引：角色编码 + 角色名称（唯一）
CREATE UNIQUE INDEX idx_sys_role_01 ON sys_role(code, title) WHERE is_deleted = false;

-- 创建普通索引：角色编码（用于查询）
CREATE UNIQUE INDEX idx_sys_role_code ON sys_role(code) WHERE is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_role_is_deleted ON sys_role(is_deleted);

-- 创建普通索引：排序索引（用于排序）
CREATE INDEX idx_sys_role_order_index ON sys_role(order_index) WHERE order_index IS NOT NULL;
