-- 删除登录日志表
DROP INDEX IF EXISTS idx_sys_login_log_status;
DROP INDEX IF EXISTS idx_sys_login_log_ip;
DROP INDEX IF EXISTS idx_sys_login_log_created_time;
DROP TABLE IF EXISTS sys_login_log;
