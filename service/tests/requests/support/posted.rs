use chrono::Utc;
use loco_rs::app::AppContext;
use serde_json::{json, Value};
use uuid::Uuid;
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};
use zerpto_order::http::IdKind;

/// An envelope of fulfillment's `goods_receipt.posted` or `delivery.posted`
/// with a fresh event id: each of `lines` is (order line, quantity) of `order`.
pub fn posted(
    event_type: &str,
    tenant: Uuid,
    order: Uuid,
    lines: &[(Uuid, &str)],
) -> EventEnvelope {
    let lines: Vec<Value> = lines
        .iter()
        .map(|(line, quantity)| {
            json!({
                "line_id": Uuid::now_v7().to_string(),
                "order_id": order.to_string(),
                "order_line_id": line.to_string(),
                "item_id": Value::Null,
                "quantity": quantity,
            })
        })
        .collect();
    EventEnvelope {
        id: Uuid::now_v7().to_string(),
        event_type: event_type.to_string(),
        tenant_id: Some(tenant.to_string()),
        occurred_at: Utc::now(),
        data: json!({
            "tenant_id": tenant.to_string(),
            "document_id": Uuid::now_v7().to_string(),
            "order_ids": [order.to_string()],
            "lines": lines,
        }),
    }
}

/// Hands the event to a consumer's handler, as the subscription would.
pub async fn hand(handler: &dyn EventHandler, ctx: &AppContext, event: EventEnvelope) {
    handler
        .handle(ctx, event)
        .await
        .expect("the handler accepts the event");
}

/// The plain UUID of an API id of `kind`.
pub fn plain(kind: IdKind, id: &Value) -> Uuid {
    kind.ids().parse(id.as_str().unwrap()).unwrap()
}
