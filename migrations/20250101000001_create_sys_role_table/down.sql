-- 删除系统角色表
DROP INDEX IF EXISTS idx_sys_role_order_index;
DROP INDEX IF EXISTS idx_sys_role_is_deleted;
DROP INDEX IF EXISTS idx_sys_role_code;
DROP INDEX IF EXISTS idx_sys_role_01;
DROP TABLE IF EXISTS sys_role;
