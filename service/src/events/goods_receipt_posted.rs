use async_trait::async_trait;
use loco_rs::{app::AppContext, Result};
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};

use super::posted_document::PostedDocument;
use crate::models::purchase_orders::Model;

/// Applies fulfillment's `goods_receipt.posted` to the purchase orders: `received_quantity` and the statuses
/// `partially_received` and `received`.
///
/// Idempotent on the envelope id; see [`Model::receive`].
pub struct GoodsReceiptPostedHandler;

#[async_trait]
impl EventHandler for GoodsReceiptPostedHandler {
    async fn handle(&self, ctx: &AppContext, event: EventEnvelope) -> Result<()> {
        let Some(document) = PostedDocument::read(&event) else {
            return Ok(());
        };
        let applied = Model::receive(
            &ctx.db,
            document.event_id,
            document.tenant_id,
            &document.lines,
        )
        .await?;
        tracing::info!(event_id = %document.event_id, applied, "goods_receipt.posted");
        Ok(())
    }
}
