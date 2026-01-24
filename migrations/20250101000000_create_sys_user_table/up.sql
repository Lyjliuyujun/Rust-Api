-- 创建系统用户表
CREATE TABLE sys_user (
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
    username VARCHAR(60) NOT NULL,
    password VARCHAR(200) NOT NULL,
    name VARCHAR(60),
    mobile VARCHAR(20),
    email VARCHAR(100),
    org_id BIGINT NOT NULL,
    nick_name VARCHAR(60),
    avatar VARCHAR(500),
    status INTEGER,
    user_type INTEGER NOT NULL DEFAULT 0,
    enabled BOOLEAN NOT NULL DEFAULT true
);

-- 创建唯一索引：用户名
CREATE UNIQUE INDEX idx_sys_user_01 ON sys_user(username) WHERE is_deleted = false;

-- 创建普通索引：组织ID
CREATE INDEX idx_sys_user_org_id ON sys_user(org_id);

-- 创建普通索引：邮箱（用于查询）
CREATE INDEX idx_sys_user_email ON sys_user(email) WHERE email IS NOT NULL;

-- 创建普通索引：手机号（用于查询）
CREATE INDEX idx_sys_user_mobile ON sys_user(mobile) WHERE mobile IS NOT NULL;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_user_is_deleted ON sys_user(is_deleted);
