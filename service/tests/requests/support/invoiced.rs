use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;
use zerpto_core::events::envelope::EventEnvelope;

/// An envelope of invoicing's `ar_invoice.posted` or `ar_invoice.voided` with a fresh event id:
/// each of `lines` is (sales order line, quantity) of `order`, followed by a line that bills no
/// sales order.
pub fn invoiced(
    event_type: &str,
    tenant: Uuid,
    invoice: Uuid,
    order: Uuid,
    lines: &[(Uuid, &str)],
) -> EventEnvelope {
    let mut lines: Vec<Value> = lines
        .iter()
        .map(|(line, quantity)| {
            json!({
                "line_id": Uuid::now_v7().to_string(),
                "quantity": quantity,
                "sales_order_id": order.to_string(),
                "sales_order_line_id": line.to_string(),
            })
        })
        .collect();
    lines.push(json!({
        "line_id": Uuid::now_v7().to_string(),
        "quantity": "1.00",
        "sales_order_id": Value::Null,
        "sales_order_line_id": Value::Null,
    }));
    EventEnvelope {
        id: Uuid::now_v7().to_string(),
        event_type: event_type.to_string(),
        tenant_id: Some(tenant.to_string()),
        occurred_at: Utc::now(),
        data: json!({
            "tenant_id": tenant.to_string(),
            "invoice_id": invoice.to_string(),
            "sales_order_ids": [order.to_string()],
            "lines": lines,
        }),
    }
}
