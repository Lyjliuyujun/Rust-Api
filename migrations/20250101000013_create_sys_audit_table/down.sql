-- 删除审计日志表
DROP INDEX IF EXISTS idx_sys_audit_event_type;
DROP INDEX IF EXISTS idx_sys_audit_tenant_id;
DROP INDEX IF EXISTS idx_sys_audit_entity_type;
DROP INDEX IF EXISTS idx_sys_audit_created_time;
DROP INDEX IF EXISTS idx_sys_audit_01;
DROP TABLE IF EXISTS sys_audit;
