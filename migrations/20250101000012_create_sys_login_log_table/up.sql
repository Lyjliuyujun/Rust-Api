-- 创建登录日志表（基于 BaseEntityCreate，仅包含创建相关字段，不可更新）
CREATE TABLE sys_login_log (
    id BIGINT PRIMARY KEY,
    created_user_id BIGINT,
    created_user_name VARCHAR(50),
    created_time TIMESTAMPTZ,
    name VARCHAR(60),
    ip VARCHAR(100),
    browser VARCHAR(100),
    os VARCHAR(100),
    device VARCHAR(50),
    browser_info TEXT,
    elapsed_milliseconds BIGINT NOT NULL DEFAULT 0,
    status BOOLEAN NOT NULL DEFAULT false,
    msg VARCHAR(500),
    result TEXT
);

-- 创建普通索引：创建时间（用于查询和排序）
CREATE INDEX idx_sys_login_log_created_time ON sys_login_log(created_time DESC);

-- 创建普通索引：IP地址（用于查询）
CREATE INDEX idx_sys_login_log_ip ON sys_login_log(ip) WHERE ip IS NOT NULL;

-- 创建普通索引：状态（用于查询）
CREATE INDEX idx_sys_login_log_status ON sys_login_log(status);
