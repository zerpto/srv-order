use loco_rs::prelude::*;

use super::{Model, OrderError, Status};

impl Model {
    /// Cancels an order nothing was delivered against: a draft or a confirmed
    /// one. Delivering (fulfillment) is relied on to move an order with posted
    /// deliveries to a delivered status.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn cancel(self, db: &DatabaseConnection) -> ModelResult<Result<Self, OrderError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        let status = Status::parse(&current.status)
            .ok_or_else(|| ModelError::msg("the order has an unknown status"))?;
        match status {
            Status::Draft | Status::Confirmed => {}
            Status::Cancelled => return Ok(Err(OrderError::AlreadyCancelled)),
            Status::PartiallyDelivered | Status::Delivered | Status::Invoiced => {
                return Ok(Err(OrderError::HasDeliveries));
            }
        }
        let mut order = current.into_active_model();
        order.status = ActiveValue::set(Status::Cancelled.as_str().to_string());
        let order = order.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(order))
    }
}
