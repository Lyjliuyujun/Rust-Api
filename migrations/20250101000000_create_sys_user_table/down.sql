-- 删除系统用户表
DROP INDEX IF EXISTS idx_sys_user_is_deleted;
DROP INDEX IF EXISTS idx_sys_user_mobile;
DROP INDEX IF EXISTS idx_sys_user_email;
DROP INDEX IF EXISTS idx_sys_user_org_id;
DROP INDEX IF EXISTS idx_sys_user_01;
DROP TABLE IF EXISTS sys_user;
