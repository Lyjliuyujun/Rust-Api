-- 创建附件表
CREATE TABLE sys_attachment (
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
    name VARCHAR(100) NOT NULL,
    path VARCHAR(200) NOT NULL,
    ext VARCHAR(50) NOT NULL,
    type VARCHAR(50) NOT NULL,
    size VARCHAR(50) NOT NULL,
    order_index INTEGER NOT NULL DEFAULT 0,
    tag VARCHAR(50)
);

-- 创建普通索引：标签（用于查询）
CREATE INDEX idx_sys_attachment_01 ON sys_attachment(tag) WHERE tag IS NOT NULL AND is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_attachment_is_deleted ON sys_attachment(is_deleted);
