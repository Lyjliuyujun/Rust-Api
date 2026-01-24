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

