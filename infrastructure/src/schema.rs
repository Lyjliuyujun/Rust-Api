use diesel::prelude::*;

diesel::table! {
    /// 系统用户表（基于 BaseEntity）
    /// 表名：sys_user
    /// 索引：idx_sys_user_01 (username, 唯一)
    sys_user (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称（最大长度50）
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        username -> Varchar,             // 账号（最大长度60，唯一索引）
        password -> Varchar,             // 密码（最大长度200）
        name -> Nullable<Varchar>,       // 姓名（最大长度60）
        mobile -> Nullable<Varchar>,     // 手机号（最大长度20）
        email -> Nullable<Varchar>,      // 邮箱（最大长度100）
        org_id -> BigInt,                // 主属部门ID
        nick_name -> Nullable<Varchar>,  // 昵称（最大长度60）
        avatar -> Nullable<Varchar>,     // 头像（最大长度500）
        status -> Nullable<Integer>,     // 用户状态（枚举：2-WaitChangePassword, 3-WaitActive）
        user_type -> Integer,            // 用户类型（枚举，默认DefaultUser）
        enabled -> Bool,                 // 启用状态（默认true）
    }
}

diesel::table! {
    /// 系统角色表（基于 BaseEntity）
    /// 表名：sys_role
    /// 索引：idx_sys_role_01 (code + title, 唯一)
    sys_role (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        code -> Varchar,                 // 角色编码（唯一）
        title -> Varchar,                // 角色名称
        description -> Nullable<Text>,   // 角色描述
        order_index -> Nullable<Integer>, // 排序
    }
}

diesel::table! {
    /// 系统组织表（基于 BaseEntity）
    /// 表名：sys_org
    /// 索引：idx_sys_org_01 (parent_id + title, 唯一)
    sys_org (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称（最大长度50）
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        parent_id -> Nullable<BigInt>,   // 父级ID（树形结构）
        title -> Varchar,                // 名称（最大长度50）
        code -> Nullable<Varchar>,       // 编码（最大长度50）
        order_index -> Nullable<Integer>, // 排序
        description -> Nullable<Text>,   // 描述（最大长度500）
        opened -> Nullable<Bool>,        // 打开状态（默认false）
        org_type -> Integer,             // Group类型（0-部门，1-项目组，2-临时组，默认0）
        status -> Integer,               // 状态（1-启用，0-禁用，默认1）
    }
}

diesel::table! {
    /// 系统资源表（基于 BaseEntity）
    /// 表名：sys_resource
    sys_resource (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        code -> Varchar,                 // 资源CODE（唯一标识）
        title -> Varchar,                // 资源名称
        description -> Nullable<Text>,   // 资源描述
        resource_type -> Integer,        // 资源类型（枚举：Group=1, Menu=2, Ability=3）
        parent_id -> Nullable<BigInt>,   // 父级ID（树形结构）
        opened -> Nullable<Bool>,        // 是否默认展开
        path -> Nullable<Varchar>,       // SPA视图组件路由Path
        link -> Nullable<Varchar>,       // 外部链接地址
        view_cache -> Bool,              // 视图组件是否启用缓存
        icon -> Nullable<Varchar>,       // ICON
        icon_type -> Integer,            // ICON呈现方式（枚举：IconFont=0, Image=1, Component=2）
        icon_color -> Nullable<Varchar>, // ICON主色
        icon_background -> Nullable<Varchar>, // ICON背景
        icon_padding -> Nullable<Varchar>, // ICON内边距
        icon_size -> Nullable<Varchar>,  // 桌面磁贴尺寸（默认"1x1"）
        hide_label -> Bool,              // 是否隐藏标题（默认false）
        disable_drag -> Bool,            // 是否禁止拖拽（默认false）
        order_index -> Nullable<Integer>, // 排序（默认0）
        is_hidden -> Bool,               // 隐藏（默认false）
        new_window -> Bool,              // 是否在新窗口中打开（默认false）
        show_in_dock -> Bool,            // 是否在Dock显示（默认false）
        dock_group -> Nullable<Varchar>, // Dock分组标识（默认"default"）
        desktop_group -> Nullable<Varchar>, // 桌面页标识（默认"default"）
        desktop_order -> Nullable<Integer>, // 桌面页内排序（默认0）
    }
}

diesel::table! {
    /// 系统API表（基于 BaseEntity）
    /// 表名：sys_api
    /// 索引：
    ///   - idx_sys_api_code (code, 唯一)
    ///   - idx_sys_api_path_method (path + method)
    sys_api (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        code -> Varchar,                 // API编码（唯一标识，最大长度100）
        name -> Varchar,                 // API名称（最大长度200）
        description -> Nullable<Text>,   // API描述（最大长度500）
        path -> Varchar,                  // API路径（最大长度500）
        method -> Varchar,               // HTTP方法（GET/POST/PUT/DELETE/ALL，最大长度10，默认"GET"）
        match_mode -> Integer,           // 匹配模式（0-精确匹配，1-路径匹配，2-前缀匹配，默认0）
        status -> Integer,              // 状态（1-启用，0-禁用，默认1）
        is_public -> Bool,               // 是否公开接口（公开接口无需权限验证，默认false）
        order_index -> Integer,         // 排序（默认0）
    }
}

diesel::table! {
    /// 角色用户关联表（基于 BaseEntity）
    /// 表名：sys_role_user
    /// 索引：idx_sys_role_user_01 (role_id + user_id, 唯一)
    sys_role_user (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        role_id -> BigInt,               // 角色ID
        user_id -> BigInt,               // 用户ID
    }
}

diesel::table! {
    /// 角色资源关联表（基于 BaseEntity）
    /// 表名：sys_role_resource
    /// 索引：idx_sys_role_resource_01 (role_id + resource_id, 唯一)
    sys_role_resource (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        role_id -> BigInt,               // 角色ID
        resource_id -> BigInt,           // 资源ID
    }
}

diesel::table! {
    /// 资源API关联表（基于 BaseEntity）
    /// 表名：sys_resource_api_relation
    /// 索引：uk_sys_resource_api_relation_resource_api (resource_id + api_id, 唯一)
    sys_resource_api_relation (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        resource_id -> BigInt,           // 资源ID
        api_id -> BigInt,                // API ID
    }
}

diesel::table! {
    /// 角色数据权限范围表（基于 BaseEntity）
    /// 表名：sys_role_data_scope
    /// 索引：uk_sys_role_data_scope_role_scope (role_id + scope_type, 唯一)
    sys_role_data_scope (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        role_id -> BigInt,               // 角色ID
        scope_type -> Integer,           // 数据权限范围类型（枚举：0-全部，1-本Group，2-个人，3-指定Group）
        config -> Nullable<Text>,        // 扩展配置（JSON格式）
    }
}

diesel::table! {
    /// 数据字典分类表（基于 BaseEntity）
    /// 表名：sys_dictionary_header
    /// 索引：idx_sys_dictionary_header_01 (code + title, 唯一)
    sys_dictionary_header (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        code -> Varchar,                 // 编码（最大长度60）
        title -> Varchar,                // 名称（最大长度60）
        description -> Nullable<Varchar>, // 描述（最大长度200）
        order_index -> Nullable<Integer>, // 排序
        ex1 -> Nullable<Varchar>,        // 扩展字段1
        ex2 -> Nullable<Varchar>,        // 扩展字段2
        ex3 -> Nullable<Varchar>,        // 扩展字段3
        ex4 -> Nullable<Varchar>,        // 扩展字段4
        ex5 -> Nullable<Varchar>,        // 扩展字段5
    }
}

diesel::table! {
    /// 数据字典明细表（基于 BaseEntity）
    /// 表名：sys_dictionary_entry
    /// 索引：idx_sys_dictionary_entry_01 (parent_id + title)
    sys_dictionary_entry (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        dictionary_header_id -> BigInt,  // 数据字典ID
        parent_id -> Nullable<BigInt>,   // 上级ID（树形结构）
        title -> Varchar,                // 名称（最大长度60）
        code -> Text,                    // 数据值（无长度限制）
        description -> Nullable<Text>,   // 描述
        order_index -> Nullable<Integer>, // 排序
        ex1 -> Nullable<Text>,         // 扩展字段1
        ex2 -> Nullable<Text>,         // 扩展字段2
        ex3 -> Nullable<Text>,         // 扩展字段3
        ex4 -> Nullable<Text>,         // 扩展字段4
        ex5 -> Nullable<Text>,         // 扩展字段5
    }
}

diesel::table! {
    /// 附件表（基于 BaseEntity）
    /// 表名：sys_attachment
    /// 索引：idx_sys_attachment_01 (tag)
    sys_attachment (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        version -> BigInt,               // 乐观锁版本号
        is_deleted -> Bool,              // 逻辑删除标记
        owner_id -> Nullable<BigInt>,    // 拥有者ID
        owner_org_id -> Nullable<BigInt>, // 拥有者部门ID
        updated_user_id -> Nullable<BigInt>,  // 更新人ID
        updated_user_name -> Nullable<Varchar>, // 更新人名称
        updated_time -> Nullable<Timestamptz>,  // 更新时间
        name -> Varchar,                 // 文件名（最大长度100）
        path -> Varchar,                 // 文件保存路径（最大长度200）
        ext -> Varchar,                  // 文件后缀（最大长度50）
        r#type -> Varchar,               // 文件类型（最大长度50，使用 r#type 避免关键字冲突）
        size -> Varchar,                 // 文件大小（最大长度50）
        order_index -> Integer,          // 序号
        tag -> Nullable<Varchar>,        // 标签（最大长度50）
    }
}

diesel::table! {
    /// 登录日志表（基于 BaseEntityCreate，仅包含创建相关字段，不可更新）
    /// 表名：sys_login_log
    sys_login_log (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        name -> Nullable<Varchar>,       // 姓名（最大长度60）
        ip -> Nullable<Varchar>,         // IP地址（最大长度100）
        browser -> Nullable<Varchar>,    // 浏览器（最大长度100）
        os -> Nullable<Varchar>,         // 操作系统（最大长度100）
        device -> Nullable<Varchar>,     // 设备（最大长度50）
        browser_info -> Nullable<Text>,  // 浏览器信息（无长度限制）
        elapsed_milliseconds -> BigInt, // 耗时（毫秒）
        status -> Bool,                  // 操作状态
        msg -> Nullable<Varchar>,        // 操作消息（最大长度500）
        result -> Nullable<Text>,        // 操作结果（无长度限制）
    }
}

diesel::table! {
    /// 审计日志表（基于 BaseEntityCreate + IBaseTenant，仅包含创建相关字段，不可更新）
    /// 表名：sys_audit
    /// 索引：idx_sys_audit_01 (id + entity_type + tenant_id, 唯一)
    sys_audit (id) {
        id -> BigInt,                    // 主键ID（雪花ID）
        created_user_id -> Nullable<BigInt>,  // 创建人ID
        created_user_name -> Nullable<Varchar>, // 创建人名称
        created_time -> Nullable<Timestamptz>,  // 创建时间
        tenant_id -> Nullable<BigInt>,   // 租户ID（不可更新）
        event_id -> Nullable<BigInt>,    // 事件唯一标识
        event_type -> Nullable<Varchar>, // 事件类型（例如：登录、登出、数据修改等）
        entity_type -> Nullable<Varchar>, // 实体类型
        property_name -> Nullable<Varchar>, // 属性名（最大长度100）
        primary_key -> BigInt,          // 主键
        before_value -> Nullable<Text>,  // 改前值
        after_value -> Nullable<Text>,   // 改后值
        description -> Nullable<Varchar>, // 描述（最大长度500）
    }
}

