-- 创建数据字典分类表
CREATE TABLE sys_dictionary_header (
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
    code VARCHAR(60) NOT NULL,
    title VARCHAR(60) NOT NULL,
    description VARCHAR(200),
    order_index INTEGER,
    ex1 VARCHAR(255),
    ex2 VARCHAR(255),
    ex3 VARCHAR(255),
    ex4 VARCHAR(255),
    ex5 VARCHAR(255)
);

-- 创建唯一索引：编码 + 名称（唯一）
CREATE UNIQUE INDEX idx_sys_dictionary_header_01 ON sys_dictionary_header(code, title) WHERE is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_dictionary_header_is_deleted ON sys_dictionary_header(is_deleted);

-- 创建普通索引：编码（用于查询）
CREATE INDEX idx_sys_dictionary_header_code ON sys_dictionary_header(code) WHERE is_deleted = false;
