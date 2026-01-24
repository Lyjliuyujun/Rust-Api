-- 删除数据字典明细表
DROP INDEX IF EXISTS idx_sys_dictionary_entry_parent_id;
DROP INDEX IF EXISTS idx_sys_dictionary_entry_is_deleted;
DROP INDEX IF EXISTS idx_sys_dictionary_entry_header_id;
DROP INDEX IF EXISTS idx_sys_dictionary_entry_01;
DROP TABLE IF EXISTS sys_dictionary_entry;
