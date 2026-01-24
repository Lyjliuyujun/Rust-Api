-- 删除数据字典分类表
DROP INDEX IF EXISTS idx_sys_dictionary_header_code;
DROP INDEX IF EXISTS idx_sys_dictionary_header_is_deleted;
DROP INDEX IF EXISTS idx_sys_dictionary_header_01;
DROP TABLE IF EXISTS sys_dictionary_header;
