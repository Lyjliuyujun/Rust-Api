pub mod base_service;
pub mod sys_user;
pub mod sys_role;
pub mod sys_org;
pub mod sys_resource;
pub mod sys_api;
pub mod auth;
pub mod sys_dictionary;
pub mod sys_attachment;
pub mod sys_login_log;
pub mod sys_audit;

pub use base_service::{IBaseService, BaseService};
