-- 创建数据字典明细表
CREATE TABLE sys_dictionary_entry (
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
    dictionary_header_id BIGINT NOT NULL,
    parent_id BIGINT,
    title VARCHAR(60) NOT NULL,
    code TEXT NOT NULL,
    description TEXT,
    order_index INTEGER,
    ex1 TEXT,
    ex2 TEXT,
    ex3 TEXT,
    ex4 TEXT,
    ex5 TEXT
);

-- 创建普通索引：父级ID + 名称（用于查询）
CREATE INDEX idx_sys_dictionary_entry_01 ON sys_dictionary_entry(parent_id, title) WHERE parent_id IS NOT NULL AND is_deleted = false;

-- 创建普通索引：数据字典ID（用于查询）
CREATE INDEX idx_sys_dictionary_entry_header_id ON sys_dictionary_entry(dictionary_header_id) WHERE is_deleted = false;

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_dictionary_entry_is_deleted ON sys_dictionary_entry(is_deleted);

-- 创建外键索引：父级ID（用于树形结构）
CREATE INDEX idx_sys_dictionary_entry_parent_id ON sys_dictionary_entry(parent_id) WHERE parent_id IS NOT NULL;
