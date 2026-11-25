use std::collections::HashMap;

use loco_rs::prelude::*;

use super::{Detail, LineDetail, Model};
use crate::models::purchase_order_lines::{Column, Entity as Lines};

impl Model {
    /// Loads the lines of each of the tenant's orders, in the order given.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        orders: Vec<Self>,
    ) -> ModelResult<Vec<Detail>> {
        if orders.is_empty() {
            return Ok(Vec::new());
        }
        let order_ids: Vec<Uuid> = orders.iter().map(|o| o.id).collect();
        let stored = Lines::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::PurchaseOrderId.is_in(order_ids))
            .order_by_asc(Column::PurchaseOrderId)
            .order_by_asc(Column::Position)
            .all(db)
            .await?;

        let mut lines: HashMap<Uuid, Vec<LineDetail>> = HashMap::new();
        for line in stored {
            lines
                .entry(line.purchase_order_id)
                .or_default()
                .push(LineDetail {
                    received_quantity: line.received_quantity,
                    // TODO(invoicing): billed quantities are invoicing's and
                    // none of its events are consumed yet.
                    billed_quantity: Decimal::ZERO,
                    line,
                });
        }
        Ok(orders
            .into_iter()
            .map(|order| Detail {
                // TODO(payment): down payments are payment's.
                down_payment_paid: Decimal::ZERO,
                down_payment_balance: Decimal::ZERO,
                lines: lines.remove(&order.id).unwrap_or_default(),
                order,
            })
            .collect())
    }

    /// [`Model::details`] of one order.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn detail<C: ConnectionTrait>(db: &C, order: Self) -> ModelResult<Detail> {
        Self::details(db, order.tenant_id, vec![order])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ModelError::msg("the order was not stored"))
    }
}
