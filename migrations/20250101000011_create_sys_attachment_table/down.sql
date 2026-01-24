-- 删除附件表
DROP INDEX IF EXISTS idx_sys_attachment_is_deleted;
DROP INDEX IF EXISTS idx_sys_attachment_01;
DROP TABLE IF EXISTS sys_attachment;
