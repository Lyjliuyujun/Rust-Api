-- 创建系统API表
CREATE TABLE sys_api (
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
    code VARCHAR(100) NOT NULL,
    name VARCHAR(200) NOT NULL,
    description TEXT,
    path VARCHAR(500) NOT NULL,
    method VARCHAR(10) NOT NULL DEFAULT 'GET',
    match_mode INTEGER NOT NULL DEFAULT 0,
    status INTEGER NOT NULL DEFAULT 1,
    is_public BOOLEAN NOT NULL DEFAULT false,
    order_index INTEGER NOT NULL DEFAULT 0
);

-- 创建唯一索引：API编码（唯一）
CREATE UNIQUE INDEX idx_sys_api_code ON sys_api(code) WHERE is_deleted = false;

-- 创建普通索引：API路径 + HTTP方法（用于查询）
CREATE INDEX idx_sys_api_path_method ON sys_api(path, method) WHERE is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_api_is_deleted ON sys_api(is_deleted);

-- 创建普通索引：状态（用于查询）
CREATE INDEX idx_sys_api_status ON sys_api(status);

-- 创建普通索引：是否公开（用于查询）
CREATE INDEX idx_sys_api_is_public ON sys_api(is_public);
