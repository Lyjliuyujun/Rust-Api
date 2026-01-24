#![allow(dead_code)]
#![allow(unused)]

pub mod error;
pub mod types;
pub mod result;
pub mod crypto;
pub mod snowflake;
pub mod cache;
pub mod auth;
pub mod dto;

pub use error::{AppError, Result};
pub use result::ApiResult;
pub use crypto::PasswordService;
pub use cache::CacheService;
pub use types::{EntityId, Pagination, PaginatedResponse};
pub use snowflake::{init_snowflake_generator, generate_snowflake_id, next_id};
pub use dto::{
    InputPage, InputFilter, OutputEntity, OutputPage, OutputFormat,
    BatchInput, BatchDeleteInput,
    OutputEntityValue, OutputPageValue, OutputFormatValue,
};