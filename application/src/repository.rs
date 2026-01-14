use async_trait::async_trait;
use shared::{Result, UserId, OrderId};
use domain::{User, Order};

/// 用户Repository trait
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: User) -> Result<()>;
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>>;
}

/// 订单Repository trait
#[async_trait]
pub trait OrderRepository: Send + Sync {
    async fn save(&self, order: Order) -> Result<()>;
    async fn find_by_id(&self, id: OrderId) -> Result<Option<Order>>;
    async fn find_by_user_id(&self, user_id: uuid::Uuid) -> Result<Vec<Order>>;
}
