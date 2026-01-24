-- 创建审计日志表（基于 BaseEntityCreate + IBaseTenant，仅包含创建相关字段，不可更新）
CREATE TABLE sys_audit (
    id BIGINT PRIMARY KEY,
    created_user_id BIGINT,
    created_user_name VARCHAR(50),
    created_time TIMESTAMPTZ,
    tenant_id BIGINT,
    event_id BIGINT,
    event_type VARCHAR(100),
    entity_type VARCHAR(100),
    property_name VARCHAR(100),
    primary_key BIGINT NOT NULL,
    before_value TEXT,
    after_value TEXT,
    description VARCHAR(500)
);

-- 创建唯一索引：ID + 实体类型 + 租户ID（唯一）
CREATE UNIQUE INDEX idx_sys_audit_01 ON sys_audit(id, entity_type, tenant_id) WHERE entity_type IS NOT NULL AND tenant_id IS NOT NULL;

-- 创建普通索引：创建时间（用于查询和排序）
CREATE INDEX idx_sys_audit_created_time ON sys_audit(created_time DESC);

-- 创建普通索引：实体类型（用于查询）
CREATE INDEX idx_sys_audit_entity_type ON sys_audit(entity_type) WHERE entity_type IS NOT NULL;

-- 创建普通索引：租户ID（用于查询）
CREATE INDEX idx_sys_audit_tenant_id ON sys_audit(tenant_id) WHERE tenant_id IS NOT NULL;

-- 创建普通索引：事件类型（用于查询）
CREATE INDEX idx_sys_audit_event_type ON sys_audit(event_type) WHERE event_type IS NOT NULL;
