use async_trait::async_trait;
use loco_rs::{app::AppContext, Result};
use serde::Deserialize;
use uuid::Uuid;
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};

use crate::models::purchase_orders::{Decision, Model};

/// What this service reads of `zerpto.iam.approval.decided`. Every field is
/// optional and unknown ones are ignored: a tolerant reader.
#[derive(Debug, Deserialize)]
struct Decided {
    tenant_id: Option<String>,
    approval_id: Option<String>,
    document_type: Option<String>,
    document_id: Option<String>,
    status: Option<String>,
}

/// Applies IAM's decision on a purchase order's approval request: approved
/// moves the order to `approved` (and records `purchase_order.approved`),
/// rejected returns it to `draft`.
///
/// Idempotent on the envelope id. Ignores other document types, unknown
/// decisions, and decisions for an order that is no longer pending approval.
pub struct ApprovalDecidedHandler;

#[async_trait]
impl EventHandler for ApprovalDecidedHandler {
    async fn handle(&self, ctx: &AppContext, event: EventEnvelope) -> Result<()> {
        let Ok(data) = serde_json::from_value::<Decided>(event.data.clone()) else {
            tracing::warn!(event_id = %event.id, "approval.decided has no readable data; dropped");
            return Ok(());
        };
        if data.document_type.as_deref() != Some("purchase_order") {
            return Ok(());
        }
        let Some(decision) = data.status.as_deref().and_then(Decision::parse) else {
            return Ok(());
        };
        let uuid = |value: Option<&str>| value.and_then(|v| Uuid::parse_str(v).ok());
        let tenant = data.tenant_id.as_deref().or(event.tenant_id.as_deref());
        let (Some(event_id), Some(tenant_id), Some(order_id), Some(approval_id)) = (
            uuid(Some(&event.id)),
            uuid(tenant),
            uuid(data.document_id.as_deref()),
            uuid(data.approval_id.as_deref()),
        ) else {
            // It can never succeed, so do not have it redelivered.
            tracing::warn!(event_id = %event.id, "approval.decided has a malformed id; dropped");
            return Ok(());
        };
        let changed = Model::decide(
            &ctx.db,
            event_id,
            tenant_id,
            order_id,
            approval_id,
            decision,
        )
        .await?;
        tracing::info!(%event_id, %order_id, ?decision, changed, "approval decided");
        Ok(())
    }
}
