use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::prelude::Decimal;

use super::{Model, OrderError, Status, StockCheck};
use crate::models::sales_order_lines;

impl Model {
    /// Confirms a draft: the customer is committed to, and stocked items must
    /// be available. Stock on hand, less what other orders still owe of the
    /// item, has to cover this order. There are no backorders.
    ///
    /// The tenant's confirmations take a transaction-scoped advisory lock, so
    /// one counts what is owed only after the one before it has committed, and
    /// two never take the same stock.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn confirm(
        self,
        db: &DatabaseConnection,
        stock: &StockCheck,
    ) -> ModelResult<Result<Self, OrderError>> {
        let txn = db.begin().await?;
        // Only a UUID goes into the statement.
        txn.execute_unprepared(&format!(
            "SELECT pg_advisory_xact_lock(hashtextextended('sales-order-confirm:{}', 0))",
            self.tenant_id
        ))
        .await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Draft.as_str() {
            return Ok(Err(OrderError::NotConfirmable));
        }
        let lines = sales_order_lines::Entity::find()
            .filter(sales_order_lines::Column::TenantId.eq(self.tenant_id))
            .filter(sales_order_lines::Column::SalesOrderId.eq(self.id))
            .all(&txn)
            .await?;
        if lines.is_empty() {
            return Ok(Err(OrderError::HasNoLines));
        }
        // What the order asks of each stocked item, over all its lines.
        let mut wanted: HashMap<Uuid, Decimal> = HashMap::new();
        for line in &lines {
            let Some(item_id) = line.item_id else {
                continue;
            };
            if !stock.items.contains(&item_id) {
                return Ok(Err(OrderError::ChangedWhileConfirming));
            }
            if stock.on_hand.contains_key(&item_id) {
                *wanted.entry(item_id).or_default() += line.quantity;
            }
        }
        if !wanted.is_empty() {
            let item_ids = wanted.keys().copied().collect();
            let owed = Self::owed(&txn, self.tenant_id, item_ids, self.id).await?;
            let short = wanted.iter().any(|(item_id, quantity)| {
                let on_hand = stock.on_hand.get(item_id).copied().unwrap_or_default();
                *quantity > on_hand - owed.get(item_id).copied().unwrap_or_default()
            });
            if short {
                return Ok(Err(OrderError::InsufficientStock));
            }
        }
        let mut order = current.into_active_model();
        order.status = ActiveValue::set(Status::Confirmed.as_str().to_string());
        let order = order.update(&txn).await?;
        crate::events::sales_order_confirmed(&txn, &order).await?;
        txn.commit().await?;
        Ok(Ok(order))
    }
}
