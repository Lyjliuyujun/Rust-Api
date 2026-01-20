use serde::Deserialize;
use tracing::{warn, info};

/// 雪花ID生成器配置
#[derive(Debug, Deserialize, Clone)]
pub struct SnowflakeConfig {
    /// 机器ID (0-31，传统方式) 或 (0-1023，扁平化方式)
    /// 如果使用传统方式（合并 datacenter_id 和 machine_id），范围应为 0-31
    /// 如果使用扁平化方式（直接使用 machine_id），范围应为 0-1023
    pub machine_id: u64,
    
    /// 数据中心ID (0-31，5位)
    /// 采用方案二（合并方式）时，与 machine_id 合并为 10位机器标识
    pub datacenter_id: u64,
}

impl Default for SnowflakeConfig {
    fn default() -> Self {
        Self {
            machine_id: 0,
            datacenter_id: 0,
        }
    }
}

impl SnowflakeConfig {
    /// 验证并修正配置有效性（生产级：自动修正+日志记录）
    /// 
    /// 合并 datacenter_id 和 machine_id
    /// - datacenter_id 范围：0-31（5位）
    /// - machine_id 范围：0-31（5位）
    /// - 合并后的 machine_id 范围：0-1023（10位）
    /// 
    /// 如果配置值超出范围，会自动修正为最大值，并记录警告日志
    /// 
    /// # Returns
    /// * `(u64, u64)` - 修正后的 (datacenter_id, machine_id)
    pub fn validate_and_fix(&mut self) -> (u64, u64) {
        const DATACENTER_ID_MAX: u64 = 31; // 5位：0b11111
        const MACHINE_ID_MAX: u64 = 31;    // 5位：0b11111
        
        let original_datacenter_id = self.datacenter_id;
        let original_machine_id = self.machine_id;
        
        // 验证并修正 datacenter_id
        if self.datacenter_id > DATACENTER_ID_MAX {
            warn!(
                "雪花ID配置校验：datacenter_id={} 超出最大值 {}，已自动修正为最大值。请检查配置文件中的 datacenter_id 设置。",
                original_datacenter_id, DATACENTER_ID_MAX
            );
            self.datacenter_id = DATACENTER_ID_MAX;
        }
        
        // 验证并修正 machine_id
        if self.machine_id > MACHINE_ID_MAX {
            warn!(
                "雪花ID配置校验：machine_id={} 超出最大值 {}，已自动修正为最大值。请检查配置文件中的 machine_id 设置。",
                original_machine_id, MACHINE_ID_MAX
            );
            self.machine_id = MACHINE_ID_MAX;
        }
        
        // 计算合并后的 machine_id（用于初始化生成器）
        let combined_machine_id = (self.datacenter_id << 5) | self.machine_id;
        
        // 验证合并后的 machine_id（应该是 0-1023）
        if combined_machine_id > 1023 {
            // 理论上不应该发生（因为已修正了 datacenter_id 和 machine_id）
            warn!(
                "雪花ID配置校验：合并后的 machine_id={} 超出最大值 1023，这不应该发生。datacenter_id={}, machine_id={}",
                combined_machine_id, self.datacenter_id, self.machine_id
            );
        }
        
        // 如果配置值被修正，记录信息日志
        if original_datacenter_id != self.datacenter_id || original_machine_id != self.machine_id {
            info!(
                "雪花ID配置已自动修正：datacenter_id {} -> {}, machine_id {} -> {}，合并后的 machine_id = {}",
                original_datacenter_id, self.datacenter_id,
                original_machine_id, self.machine_id,
                combined_machine_id
            );
        } else {
            info!(
                "雪花ID配置校验通过：datacenter_id={}, machine_id={}，合并后的 machine_id={}",
                self.datacenter_id, self.machine_id, combined_machine_id
            );
        }
        
        (self.datacenter_id, self.machine_id)
    }
    
    /// 计算合并后的 machine_id（用于初始化生成器）
    /// 
    /// 公式：combined_machine_id = (datacenter_id << 5) | machine_id
    /// 
    /// # Returns
    /// * `u64` - 合并后的 machine_id (0-1023)
    pub fn combined_machine_id(&self) -> u64 {
        (self.datacenter_id << 5) | self.machine_id
    }
    
    /// 验证配置有效性（旧方法，保留以便向后兼容）
    /// 
    /// # Returns
    /// * `Ok(())` - 配置有效
    /// * `Err(String)` - 配置无效的错误信息
    /// 
    /// # Deprecated
    /// 建议使用 `validate_and_fix()` 方法，它会自动修正配置值并记录日志
    #[deprecated(note = "建议使用 validate_and_fix() 方法")]
    pub fn validate(&self) -> Result<(), String> {
        const DATACENTER_ID_MAX: u64 = 31;
        const MACHINE_ID_MAX: u64 = 31;
        
        if self.datacenter_id > DATACENTER_ID_MAX {
            return Err(format!(
                "datacenter_id 超出有效范围: {}（必须在 0-{} 之间）",
                self.datacenter_id, DATACENTER_ID_MAX
            ));
        }
        
        if self.machine_id > MACHINE_ID_MAX {
            return Err(format!(
                "machine_id 超出有效范围: {}（必须在 0-{} 之间）",
                self.machine_id, MACHINE_ID_MAX
            ));
        }
        
        Ok(())
    }
}