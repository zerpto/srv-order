use async_trait::async_trait;
use loco_rs::{app::AppContext, Result};
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};

use super::invoiced_document::InvoicedDocument;
use crate::models::sales_orders::{InvoiceChange, Model};

/// Applies invoicing's `ar_invoice.posted` to the sales orders: `invoiced_quantity` and the status
/// `invoiced`.
///
/// Idempotent on the envelope id and on the invoice id; see [`Model::invoice`].
pub struct ArInvoicePostedHandler;

#[async_trait]
impl EventHandler for ArInvoicePostedHandler {
    async fn handle(&self, ctx: &AppContext, event: EventEnvelope) -> Result<()> {
        let Some(invoice) = InvoicedDocument::read(&event) else {
            return Ok(());
        };
        let applied = Model::invoice(
            &ctx.db,
            invoice.event_id,
            invoice.tenant_id,
            invoice.invoice_id,
            InvoiceChange::Posted,
            &invoice.lines,
        )
        .await?;
        tracing::info!(event_id = %invoice.event_id, applied, "ar_invoice.posted");
        Ok(())
    }
}
