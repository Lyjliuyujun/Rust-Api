use serde::{Deserialize, Serialize};
use uuid::Uuid;
use shared::{OrderId, Result, AppError};

/// 订单状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderStatus {
    Draft,
    Pending,
    Paid,
    Shipped,
    Completed,
    Cancelled,
}

/// 订单项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderItem {
    pub product_id: Uuid,
    pub product_name: String,
    pub quantity: u32,
    pub price: f64,
}

impl OrderItem {
    pub fn total(&self) -> f64 {
        self.price * self.quantity as f64
    }
}

/// 订单实体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: OrderId,
    pub user_id: Uuid,
    pub items: Vec<OrderItem>,
    pub status: OrderStatus,
    pub total_amount: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Order {
    /// 创建新订单
    pub fn new(user_id: Uuid, items: Vec<OrderItem>) -> Result<Self> {
        if items.is_empty() {
            return Err(AppError::Business("订单项不能为空".to_string()));
        }
        
        let total_amount = items.iter().map(|item| item.total()).sum();
        
        Ok(Self {
            id: Uuid::new_v4(),
            user_id,
            items,
            status: OrderStatus::Draft,
            total_amount,
            created_at: chrono::Utc::now(),
        })
    }
    
    /// 添加订单项
    pub fn add_item(mut self, item: OrderItem) -> Result<Self> {
        self.validate_add_item(&item)?;
        self.items.push(item);
        self.recalculate_total();
        Ok(self)
    }
    
    /// 状态流转
    pub fn transition_to(mut self, new_status: OrderStatus) -> Result<Self> {
        self.validate_transition(new_status)?;
        self.status = new_status;
        Ok(self)
    }
    
    /// 验证是否可以添加订单项
    fn validate_add_item(&self, _item: &OrderItem) -> Result<()> {
        if self.status != OrderStatus::Draft {
            return Err(AppError::Business("只能修改草稿状态的订单".to_string()));
        }
        Ok(())
    }
    
    /// 验证状态流转
    fn validate_transition(&self, new_status: OrderStatus) -> Result<()> {
        match (self.status, new_status) {
            (OrderStatus::Draft, OrderStatus::Pending) => Ok(()),
            (OrderStatus::Pending, OrderStatus::Paid) => Ok(()),
            (OrderStatus::Paid, OrderStatus::Shipped) => Ok(()),
            (OrderStatus::Shipped, OrderStatus::Completed) => Ok(()),
            (OrderStatus::Pending | OrderStatus::Draft, OrderStatus::Cancelled) => Ok(()),
            _ => Err(AppError::Business(format!("不能从{:?}转换到{:?}", self.status, new_status))),
        }
    }
    
    /// 重新计算总金额
    fn recalculate_total(&mut self) {
        self.total_amount = self.items.iter().map(|item| item.total()).sum();
    }
}
