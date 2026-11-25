use chrono::Utc;
use loco_rs::app::AppContext;
use serde_json::{json, Value};
use uuid::Uuid;
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};
use zerpto_order::{events::ApprovalDecidedHandler, http::IdKind};

/// A `zerpto.iam.approval.decided` envelope with a fresh event id, about the
/// API id `order` of a purchase order.
pub fn decided(
    tenant: Uuid,
    approval: Uuid,
    order: &Value,
    document_type: &str,
    status: &str,
) -> EventEnvelope {
    let order_id = IdKind::PurchaseOrder
        .ids()
        .parse(order["id"].as_str().unwrap())
        .unwrap();
    EventEnvelope {
        id: Uuid::now_v7().to_string(),
        event_type: "approval.decided".to_string(),
        tenant_id: Some(tenant.to_string()),
        occurred_at: Utc::now(),
        data: json!({
            "tenant_id": tenant.to_string(),
            "approval_id": approval.to_string(),
            "document_type": document_type,
            "document_id": order_id.to_string(),
            "status": status,
            "decided_by": Uuid::now_v7().to_string(),
            "decided_at": Utc::now().to_rfc3339(),
            "reason": if status == "rejected" { json!("Too expensive.") } else { Value::Null },
        }),
    }
}

/// Hands the event to the consumer's handler, as the subscription would.
pub async fn deliver(ctx: &AppContext, event: EventEnvelope) {
    ApprovalDecidedHandler
        .handle(ctx, event)
        .await
        .expect("the handler accepts the event");
}
