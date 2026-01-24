-- 创建系统组织表
CREATE TABLE sys_org (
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
    parent_id BIGINT,
    title VARCHAR(50) NOT NULL,
    code VARCHAR(50),
    order_index INTEGER,
    description TEXT,
    opened BOOLEAN DEFAULT false,
    org_type INTEGER NOT NULL DEFAULT 0,
    status INTEGER NOT NULL DEFAULT 1
);

-- 创建唯一索引：父级ID + 名称（唯一）
CREATE UNIQUE INDEX idx_sys_org_01 ON sys_org(parent_id, title) WHERE is_deleted = false;

-- 创建普通索引：父级ID（用于查询子组织）
CREATE INDEX idx_sys_org_parent_id ON sys_org(parent_id) WHERE parent_id IS NOT NULL;

-- 创建普通索引：编码（用于查询）
CREATE INDEX idx_sys_org_code ON sys_org(code) WHERE code IS NOT NULL AND is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_org_is_deleted ON sys_org(is_deleted);

-- 创建普通索引：状态（用于查询）
CREATE INDEX idx_sys_org_status ON sys_org(status);

-- 创建普通索引：排序索引（用于排序）
CREATE INDEX idx_sys_org_order_index ON sys_org(order_index) WHERE order_index IS NOT NULL;
