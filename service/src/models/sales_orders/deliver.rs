use loco_rs::prelude::*;

use super::{Model, Status};
use crate::models::{
    handled_events,
    order_lines::{by_order, FulfilledLine},
    sales_order_lines,
};

impl Model {
    /// Counts a posted delivery (the event `delivery.posted`) against the
    /// tenant's order lines and moves each order to `partially_delivered` or
    /// `delivered`, or to `invoiced` when its invoices were counted first.
    ///
    /// Idempotent on `event_id`: the id is recorded in the same transaction as
    /// the quantities, so a redelivered event counts nothing. Each order's row
    /// is locked, so events, cancels and edits of one order happen one after
    /// another. An order or line the tenant does not have is left out.
    ///
    /// The goods have already moved, so the quantity is counted whatever the
    /// order's status. Only a confirmed or partially delivered order changes
    /// status, as in the monolith; a cancelled or invoiced one stays so.
    ///
    /// Returns `false` when the event was handled before.
    ///
    /// # Errors
    ///
    /// When a query fails; nothing is recorded then, so the event can be
    /// redelivered.
    pub async fn deliver(
        db: &DatabaseConnection,
        event_id: Uuid,
        tenant_id: Uuid,
        lines: &[FulfilledLine],
    ) -> ModelResult<bool> {
        let txn = db.begin().await?;
        if !handled_events::Model::record(&txn, event_id, "delivery.posted").await? {
            // Dropping the transaction rolls it back.
            return Ok(false);
        }
        for (order_id, quantities) in by_order(lines) {
            let current = match Self::lock(&txn, tenant_id, order_id).await {
                Ok(order) => order,
                Err(ModelError::EntityNotFound) => {
                    tracing::warn!(%event_id, %order_id, "delivery.posted names an unknown order");
                    continue;
                }
                Err(err) => return Err(err),
            };
            let mut stored = sales_order_lines::Entity::find()
                .filter(sales_order_lines::Column::TenantId.eq(tenant_id))
                .filter(sales_order_lines::Column::SalesOrderId.eq(order_id))
                .all(&txn)
                .await?;
            let mut counted = false;
            for (line_id, quantity) in quantities {
                let Some(line) = stored.iter_mut().find(|line| line.id == line_id) else {
                    tracing::warn!(%event_id, %order_id, %line_id, "delivery.posted names an unknown order line");
                    continue;
                };
                let mut active = line.clone().into_active_model();
                active.delivered_quantity = ActiveValue::set(line.delivered_quantity + quantity);
                *line = active.update(&txn).await?;
                counted = true;
            }
            if !counted {
                continue;
            }
            let open = [
                Status::Confirmed.as_str(),
                Status::PartiallyDelivered.as_str(),
            ]
            .contains(&current.status.as_str());
            let status = if !open {
                tracing::warn!(%event_id, %order_id, status = %current.status, "delivery.posted for an order that is not open; status kept");
                current.status.clone()
            } else {
                Status::of_progress(&stored).as_str().to_string()
            };
            // Written even when unchanged, so `updated_at` follows the lines.
            let mut order = current.into_active_model();
            order.status = ActiveValue::set(status);
            order.update(&txn).await?;
        }
        txn.commit().await?;
        Ok(true)
    }
}
