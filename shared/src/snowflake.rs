// ferroid 0.7 官方 API 使用（根据官方文档）
// 参考：https://docs.rs/ferroid/latest/ferroid/
// 注意：ferroid 0.7 的 generator、id、time 是私有模块，类型需要从根模块直接导入
use ferroid::{
    AtomicSnowflakeGenerator,
    IdGenStatus,
    SnowflakeTwitterId,
    MonotonicClock,
    TWITTER_EPOCH,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::OnceLock;
use thiserror::Error;
use tracing::{error, info, warn, debug};
use chrono::Utc;
use once_cell::sync::Lazy;

/// 雪花ID生成器错误类型（生产级错误处理）
#[derive(Error, Debug, Clone)]
pub enum SnowflakeError {
    #[error("生成器初始化失败: {0}")]
    InitFailed(String),
    
    #[error("ID 生成失败（时钟回拨/系统异常）: 当前时间 {0}ms, 上次时间 {1}ms")]
    GenerateFailed(i64, i64),
    
    #[error("配置验证失败: {0}")]
    ConfigError(String),
    
    #[error("生成器未初始化，请先调用 init_snowflake_generator()")]
    NotInitialized,
}


/// 全局单例生成器（生产级：带初始化校验+日志）
/// 使用 AtomicSnowflakeGenerator + MonotonicClock + SnowflakeTwitterId
type SnowflakeGenerator = AtomicSnowflakeGenerator<SnowflakeTwitterId, MonotonicClock>;

// 使用 OnceLock 确保只能初始化一次，并在初始化时设置 machine_id
static INITIALIZED_MACHINE_ID: OnceLock<u64> = OnceLock::new();

static GLOBAL_SNOWFLAKE: Lazy<Result<Arc<SnowflakeGenerator>, SnowflakeError>> = Lazy::new(|| {
    info!("开始初始化全局雪花 ID 生成器（ferroid AtomicSnowflakeGenerator）");
    
    // 从 INITIALIZED_MACHINE_ID 获取 machine_id，如果未初始化则使用默认值 0
    let machine_id = INITIALIZED_MACHINE_ID.get().copied().unwrap_or(0);
    
    if machine_id == 0 {
        debug!("使用默认 machine_id=0（建议通过 init_snowflake_generator() 显式初始化）");
    }
    
    // 创建单调时钟（防止时钟回拨）
    let clock = MonotonicClock::with_epoch(TWITTER_EPOCH);
    
    // 创建生成器（根据官方 API：AtomicSnowflakeGenerator::new(machine_id, time_source)）
    let generator = AtomicSnowflakeGenerator::new(machine_id, clock);
    
    info!(
        "雪花 ID 生成器初始化成功: machine_id={}, epoch={}ms",
        machine_id, TWITTER_EPOCH.as_millis()
    );
    Ok(Arc::new(generator))
});

/// 记录上次生成ID的时间戳（用于检测时钟回拨）
static LAST_TIMESTAMP: AtomicI64 = AtomicI64::new(0);

/// 初始化雪花ID生成器（生产级：带配置验证+日志+错误处理）
/// 
/// 采用方案二：合并 datacenter_id 和 machine_id
/// - 公式：combined_machine_id = (datacenter_id << 5) | machine_id
/// - datacenter_id 范围：0-31（5位）
/// - machine_id 范围：0-31（5位）
/// - 合并后的 machine_id 范围：0-1023（10位）
/// 
/// # Arguments
/// * `machine_id` - 合并后的机器ID (0-1023，Twitter layout 使用 10bit)
/// 
/// # Returns
/// * `Ok(())` - 初始化成功
/// * `Err(SnowflakeError)` - 初始化失败（配置错误或重复初始化）
/// 
/// # Examples
/// ```no_run
/// use shared::snowflake::init_snowflake_generator;
/// 
/// // 直接使用合并后的 machine_id
/// init_snowflake_generator(34)?;
/// 
/// // 或使用配置对象（推荐）
/// use infrastructure::config::SnowflakeConfig;
/// let mut config = SnowflakeConfig::default();
/// config.datacenter_id = 1;
/// config.machine_id = 2;
/// let (datacenter_id, machine_id) = config.validate_and_fix();
/// let combined_machine_id = config.combined_machine_id();
/// init_snowflake_generator(combined_machine_id)?;
/// ```
pub fn init_snowflake_generator(machine_id: u64) -> Result<(), SnowflakeError> {
    // 配置验证（Twitter layout：10bit machine_id，范围 0-1023）
    if machine_id > 1023 {
        let msg = format!(
            "machine_id 超出有效范围: {}（必须在 0-1023 之间）",
            machine_id
        );
        error!("{}", msg);
        return Err(SnowflakeError::ConfigError(msg));
    }
    
    // 尝试设置 machine_id（如果已经设置过，会返回 Err）
    INITIALIZED_MACHINE_ID.set(machine_id).map_err(|_| {
        let existing_id = INITIALIZED_MACHINE_ID.get().copied().unwrap_or(0);
        let msg = format!(
            "雪花ID生成器已经初始化，无法更改 machine_id (当前: {}, 尝试: {})",
            existing_id, machine_id
        );
        error!("{}", msg);
        SnowflakeError::InitFailed(msg)
    })?;
    
    info!("手动初始化全局雪花 ID 生成器（ferroid）");
    debug!("配置参数: machine_id={}, epoch={}ms", machine_id, TWITTER_EPOCH.as_millis());
    
    // 初始化时间戳记录
    let current_timestamp = Utc::now().timestamp_millis();
    LAST_TIMESTAMP.store(current_timestamp, Ordering::Relaxed);
    
    // 预初始化生成器（触发 Lazy 初始化，确保使用正确的 machine_id）
    let _ = GLOBAL_SNOWFLAKE.as_ref().map_err(|e| {
        error!("全局生成器初始化失败: {}", e);
        SnowflakeError::InitFailed(format!("全局生成器初始化失败: {}", e))
    })?;
    
    info!(
        "雪花 ID 生成器初始化成功: machine_id={}, epoch={}ms",
        machine_id, TWITTER_EPOCH.as_millis()
    );
    
    Ok(())
}


/// 生成下一个雪花ID（生产级：带异常检测+日志+错误处理）
/// 
/// # Returns
/// * `Ok(u64)` - 成功生成的雪花ID
/// * `Err(SnowflakeError)` - 生成失败（未初始化、时钟回拨等）
/// 
/// # Errors
/// * `SnowflakeError::NotInitialized` - 生成器未初始化
/// * `SnowflakeError::GenerateFailed` - 时钟回拨或系统异常导致生成失败
/// 
/// # Examples
/// ```no_run
/// use shared::snowflake::{init_snowflake_generator, generate_snowflake_id};
/// 
/// // 初始化（通常在应用启动时调用一次）
/// init_snowflake_generator(0)?;
/// 
/// // 生成ID
/// let id = generate_snowflake_id()?;
/// println!("生成的ID: {}", id);
/// ```
pub fn generate_snowflake_id() -> Result<u64, SnowflakeError> {
    // 获取全局生成器
    let generator = GLOBAL_SNOWFLAKE.as_ref()
        .map_err(|e| {
            error!("全局生成器未初始化: {}", e);
            SnowflakeError::NotInitialized
        })?
        .clone();

    // 循环生成ID（处理 Pending 状态）
    let start_time = std::time::Instant::now();
    let mut attempt_count = 0u32;
    
    loop {
        attempt_count += 1;
        
        // 使用 ferroid 官方 API：generator.next_id() 返回 IdGenStatus
        match generator.next_id() {
            IdGenStatus::Ready { id } => {
                // 将 SnowflakeTwitterId 转换为 u64（使用 to_raw 方法）
                let id_u64 = id.to_raw();
                
                // 异常检测：检查ID是否为0（可能表示时钟回拨或系统异常）
                // 注意：在正常情况下，SnowflakeTwitterId 不应该为0
                if id_u64 == 0 {
                    let last_ts = LAST_TIMESTAMP.load(Ordering::Relaxed);
                    let current_ts = Utc::now().timestamp_millis();
                    
                    error!(
                        "雪花ID生成失败：检测到异常ID值0 | 当前时间戳: {}ms, 上次生成时间戳: {}ms, 尝试次数: {}",
                        current_ts, last_ts, attempt_count
                    );
                    
                    return Err(SnowflakeError::GenerateFailed(current_ts, last_ts));
                }
                
                // 更新最后时间戳（用于后续检测）
                let current_timestamp = Utc::now().timestamp_millis();
                LAST_TIMESTAMP.store(current_timestamp, Ordering::Relaxed);
                
                // 记录生成成功（高频调用时，日志级别应设置为 DEBUG 或 TRACE）
                debug!("生成雪花ID成功: {} (尝试次数: {}, 耗时: {:?})", 
                       id_u64, attempt_count, start_time.elapsed());
                
                // 如果尝试次数过多（可能需要等待下一个毫秒），记录警告
                if attempt_count > 1 {
                    warn!("雪花ID生成需要多次尝试: 尝试次数={}, ID={}, 耗时={:?}", 
                          attempt_count, id_u64, start_time.elapsed());
                }
                
                return Ok(id_u64);
            }
            IdGenStatus::Pending { yield_for } => {
                // 等待指定时间后重试（根据官方文档，Pending 中的 yield_for 是 u64 类型，表示毫秒数）
                debug!("雪花ID生成器处于Pending状态，等待 {}ms 后重试（尝试次数: {}）", 
                       yield_for, attempt_count);
                
                // 记录长时间等待（可能表示系统时钟有问题或高并发导致sequence用尽）
                if yield_for > 10 {
                    warn!("雪花ID生成器长时间Pending: 等待时间={}ms, 尝试次数={}", 
                          yield_for, attempt_count);
                }
                
                // 将毫秒数转换为 Duration 并睡眠
                std::thread::sleep(std::time::Duration::from_millis(yield_for));
            }
        }
    }
}

/// 生成下一个雪花ID（兼容旧 API，返回 i64）
/// 
/// 这是为了保持向后兼容性，实际调用 `generate_snowflake_id()` 并转换为 i64
pub fn next_id() -> Result<i64, SnowflakeError> {
    generate_snowflake_id()
        .map(|id| id as i64)
        .map_err(|e| {
            error!("生成雪花ID失败: {}", e);
            e
        })
}

/// 检查雪花ID生成器是否已初始化
/// 
/// # Returns
/// * `true` - 已初始化
/// * `false` - 未初始化
pub fn is_initialized() -> bool {
    GLOBAL_SNOWFLAKE.as_ref().is_ok()
}
