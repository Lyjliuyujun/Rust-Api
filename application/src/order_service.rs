use std::sync::Arc;
use shared::{Result, OrderId, UserId};
use domain::{Order, OrderStatus, OrderItem};
use super::repository::{OrderRepository, UserRepository};

/// 创建订单命令
#[derive(Debug, serde::Deserialize)]
pub struct CreateOrderCommand {
    pub user_id: uuid::Uuid,
    pub items: Vec<OrderItem>,
}

/// 订单服务
pub struct OrderService {
    order_repo: Arc<dyn OrderRepository>,
    user_repo: Arc<dyn UserRepository>,
}

impl OrderService {
    pub fn new(
        order_repo: Arc<dyn OrderRepository>,
        user_repo: Arc<dyn UserRepository>,
    ) -> Self {
        Self {
            order_repo,
            user_repo,
        }
    }
    
    /// 创建订单
    pub async fn create_order(&self, cmd: CreateOrderCommand) -> Result<OrderId> {
        // 验证用户存在
        let user_id: UserId = cmd.user_id;
        self.user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("用户 {} 不存在", cmd.user_id)))?;
        
        // 创建订单
        let order = Order::new(cmd.user_id, cmd.items)?;
        let order_id = order.id;
        
        // 保存订单
        self.order_repo.save(order).await?;
        
        Ok(order_id)
    }
    
    /// 根据ID获取订单
    pub async fn get_order_by_id(&self, id: OrderId) -> Result<Option<Order>> {
        self.order_repo.find_by_id(id).await
    }
    
    /// 更新订单状态
    pub async fn update_order_status(&self, id: OrderId, status: OrderStatus) -> Result<()> {
        let mut order = self.order_repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| shared::AppError::NotFound(format!("订单 {} 不存在", id)))?;
        
        order = order.transition_to(status)?;
        self.order_repo.save(order).await?;
        
        Ok(())
    }
    
    /// 获取用户的订单列表
    pub async fn get_user_orders(&self, user_id: uuid::Uuid) -> Result<Vec<Order>> {
        self.order_repo.find_by_user_id(user_id).await
    }
}
