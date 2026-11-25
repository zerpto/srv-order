use std::collections::BTreeMap;

use loco_rs::prelude::*;

use super::{InvoiceChange, Model, Status};
use crate::models::{
    counted_invoices, handled_events,
    order_lines::{by_order, FulfilledLine},
    sales_order_lines,
};

impl Model {
    /// Counts a posted invoice (`ar_invoice.posted`) against the tenant's order lines, or takes a
    /// voided one (`ar_invoice.voided`) back, and moves each confirmed order to the status its
    /// lines now say: `invoiced` once every line is delivered and invoiced in full.
    ///
    /// Idempotent on `event_id`, and on `invoice_id`: an invoice is counted once and taken back
    /// once, and a void that arrives before its posting leaves both without effect. Each order's
    /// row is locked while it is counted. An order or line the tenant does not have is left out. A
    /// draft or cancelled order keeps its status.
    ///
    /// Returns `false` when the event was handled before.
    ///
    /// # Errors
    ///
    /// When a query fails; nothing is recorded then, so the event can be redelivered.
    pub async fn invoice(
        db: &DatabaseConnection,
        event_id: Uuid,
        tenant_id: Uuid,
        invoice_id: Uuid,
        change: InvoiceChange,
        lines: &[FulfilledLine],
    ) -> ModelResult<bool> {
        let txn = db.begin().await?;
        if !handled_events::Model::record(&txn, event_id, change.event_type()).await? {
            // Dropping the transaction rolls it back.
            return Ok(false);
        }
        let counts = match change {
            InvoiceChange::Posted => {
                counted_invoices::Model::count(&txn, tenant_id, invoice_id).await?
            }
            InvoiceChange::Voided => {
                counted_invoices::Model::uncount(&txn, tenant_id, invoice_id).await?
            }
        };
        let orders = if counts {
            by_order(lines)
        } else {
            BTreeMap::new()
        };
        for (order_id, quantities) in orders {
            let current = match Self::lock(&txn, tenant_id, order_id).await {
                Ok(order) => order,
                Err(ModelError::EntityNotFound) => {
                    tracing::warn!(%event_id, %order_id, "an invoice event names an unknown order");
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
                    tracing::warn!(%event_id, %order_id, %line_id, "an invoice event names an unknown order line");
                    continue;
                };
                let invoiced = match change {
                    InvoiceChange::Posted => line.invoiced_quantity + quantity,
                    InvoiceChange::Voided => line.invoiced_quantity - quantity,
                };
                let mut active = line.clone().into_active_model();
                active.invoiced_quantity = ActiveValue::set(invoiced);
                *line = active.update(&txn).await?;
                counted = true;
            }
            if !counted {
                continue;
            }
            let status = match Status::parse(&current.status) {
                Some(
                    Status::Confirmed
                    | Status::PartiallyDelivered
                    | Status::Delivered
                    | Status::Invoiced,
                ) => Status::of_progress(&stored).as_str().to_string(),
                _ => current.status.clone(),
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
