use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::DateTime;
use chrono::Utc;

/// 领域事件枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DomainEvent {
    OrderCreated(OrderCreatedEvent),
    OrderPaid(OrderPaidEvent),
    OrderCancelled(OrderCancelledEvent),
    UserCreated(UserCreatedEvent),
}

/// 订单创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderCreatedEvent {
    pub order_id: Uuid,
    pub user_id: Uuid,
    pub total_amount: f64,
    pub occurred_at: DateTime<Utc>,
}

/// 订单支付事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderPaidEvent {
    pub order_id: Uuid,
    pub user_id: Uuid,
    pub amount: f64,
    pub occurred_at: DateTime<Utc>,
}

/// 订单取消事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderCancelledEvent {
    pub order_id: Uuid,
    pub user_id: Uuid,
    pub reason: String,
    pub occurred_at: DateTime<Utc>,
}

/// 用户创建事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreatedEvent {
    pub user_id: Uuid,
    pub username: String,
    pub email: String,
    pub occurred_at: DateTime<Utc>,
}

impl DomainEvent {
    /// 获取路由键（用于消息队列）
    pub fn routing_key(&self) -> String {
        match self {
            DomainEvent::OrderCreated(_) => "order.created".to_string(),
            DomainEvent::OrderPaid(_) => "order.paid".to_string(),
            DomainEvent::OrderCancelled(_) => "order.cancelled".to_string(),
            DomainEvent::UserCreated(_) => "user.created".to_string(),
        }
    }
}
