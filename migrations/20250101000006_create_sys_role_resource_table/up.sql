-- 创建角色资源关联表
CREATE TABLE sys_role_resource (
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
    resource_id BIGINT NOT NULL
);

-- 创建唯一索引：角色ID + 资源ID（唯一）
CREATE UNIQUE INDEX idx_sys_role_resource_01 ON sys_role_resource(role_id, resource_id) WHERE is_deleted = false;

-- 创建普通索引：角色ID（用于查询）
CREATE INDEX idx_sys_role_resource_role_id ON sys_role_resource(role_id) WHERE is_deleted = false;

-- 创建普通索引：资源ID（用于查询）
CREATE INDEX idx_sys_role_resource_resource_id ON sys_role_resource(resource_id) WHERE is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_role_resource_is_deleted ON sys_role_resource(is_deleted);
