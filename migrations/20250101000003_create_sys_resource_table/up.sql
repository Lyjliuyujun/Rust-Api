-- 创建系统资源表
CREATE TABLE sys_resource (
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
    code VARCHAR(255) NOT NULL,
    title VARCHAR(255) NOT NULL,
    description TEXT,
    resource_type INTEGER NOT NULL DEFAULT 1,
    parent_id BIGINT,
    opened BOOLEAN,
    path VARCHAR(500),
    link VARCHAR(500),
    view_cache BOOLEAN NOT NULL DEFAULT false,
    icon VARCHAR(255),
    icon_type INTEGER NOT NULL DEFAULT 0,
    icon_color VARCHAR(50),
    icon_background VARCHAR(50),
    icon_padding VARCHAR(50),
    icon_size VARCHAR(10) DEFAULT '1x1',
    hide_label BOOLEAN NOT NULL DEFAULT false,
    disable_drag BOOLEAN NOT NULL DEFAULT false,
    order_index INTEGER DEFAULT 0,
    is_hidden BOOLEAN NOT NULL DEFAULT false,
    new_window BOOLEAN NOT NULL DEFAULT false,
    show_in_dock BOOLEAN NOT NULL DEFAULT false,
    dock_group VARCHAR(50) DEFAULT 'default',
    desktop_group VARCHAR(50) DEFAULT 'default',
    desktop_order INTEGER DEFAULT 0
);

-- 创建唯一索引：资源CODE（唯一）
CREATE UNIQUE INDEX idx_sys_resource_code ON sys_resource(code) WHERE is_deleted = false;

-- 创建普通索引：父级ID（用于查询子资源）
CREATE INDEX idx_sys_resource_parent_id ON sys_resource(parent_id) WHERE parent_id IS NOT NULL;

-- 创建普通索引：资源类型（用于查询）
CREATE INDEX idx_sys_resource_type ON sys_resource(resource_type);

-- 创建普通索引：逻辑删除标记（用于查询）
CREATE INDEX idx_sys_resource_is_deleted ON sys_resource(is_deleted);

-- 创建普通索引：排序索引（用于排序）
CREATE INDEX idx_sys_resource_order_index ON sys_resource(order_index) WHERE order_index IS NOT NULL;
