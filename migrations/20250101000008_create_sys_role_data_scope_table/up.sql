-- 创建角色数据权限范围表
CREATE TABLE sys_role_data_scope (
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
    role_id BIGINT NOT NULL,
    scope_type INTEGER NOT NULL,
    config TEXT
);

-- 创建唯一索引：角色ID + 范围类型（唯一）
CREATE UNIQUE INDEX uk_sys_role_data_scope_role_scope ON sys_role_data_scope(role_id, scope_type) WHERE is_deleted = false;

-- 创建普通索引：角色ID（用于查询）
CREATE INDEX idx_sys_role_data_scope_role_id ON sys_role_data_scope(role_id) WHERE is_deleted = false;

-- 创建普通索引：范围类型（用于查询）
CREATE INDEX idx_sys_role_data_scope_scope_type ON sys_role_data_scope(scope_type) WHERE is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_role_data_scope_is_deleted ON sys_role_data_scope(is_deleted);
