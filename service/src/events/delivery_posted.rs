use async_trait::async_trait;
use loco_rs::{app::AppContext, Result};
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};

use super::posted_document::PostedDocument;
use crate::models::sales_orders::Model;

/// Applies fulfillment's `delivery.posted` to the sales orders: `delivered_quantity` and the statuses
/// `partially_delivered` and `delivered`.
///
/// Idempotent on the envelope id; see [`Model::deliver`].
pub struct DeliveryPostedHandler;

#[async_trait]
impl EventHandler for DeliveryPostedHandler {
    async fn handle(&self, ctx: &AppContext, event: EventEnvelope) -> Result<()> {
        let Some(document) = PostedDocument::read(&event) else {
            return Ok(());
        };
        let applied = Model::deliver(
            &ctx.db,
            document.event_id,
            document.tenant_id,
            &document.lines,
        )
        .await?;
        tracing::info!(event_id = %document.event_id, applied, "delivery.posted");
        Ok(())
    }
}
