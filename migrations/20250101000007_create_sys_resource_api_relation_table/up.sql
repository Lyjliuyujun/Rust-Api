-- 创建资源API关联表
CREATE TABLE sys_resource_api_relation (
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
    resource_id BIGINT NOT NULL,
    api_id BIGINT NOT NULL
);

-- 创建唯一索引：资源ID + API ID（唯一）
CREATE UNIQUE INDEX uk_sys_resource_api_relation_resource_api ON sys_resource_api_relation(resource_id, api_id) WHERE is_deleted = false;

-- 创建普通索引：资源ID（用于查询）
CREATE INDEX idx_sys_resource_api_relation_resource_id ON sys_resource_api_relation(resource_id) WHERE is_deleted = false;

-- 创建普通索引：API ID（用于查询）
CREATE INDEX idx_sys_resource_api_relation_api_id ON sys_resource_api_relation(api_id) WHERE is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_resource_api_relation_is_deleted ON sys_resource_api_relation(is_deleted);
