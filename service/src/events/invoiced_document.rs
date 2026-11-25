use serde::Deserialize;
use uuid::Uuid;
use zerpto_core::{events::envelope::EventEnvelope, helpers::parse_amount};

use crate::models::order_lines::FulfilledLine;

/// What this service reads of invoicing's `ar_invoice.posted` and `ar_invoice.voided`. Every
/// field is optional and unknown ones are ignored: a tolerant reader.
#[derive(Debug, Deserialize)]
struct Invoice {
    tenant_id: Option<String>,
    #[serde(rename = "invoice_id")]
    id: Option<String>,
    lines: Option<Vec<InvoiceLine>>,
}

#[derive(Debug, Deserialize)]
struct InvoiceLine {
    sales_order_id: Option<String>,
    sales_order_line_id: Option<String>,
    quantity: Option<String>,
}

/// A customer invoice as this service counts it.
pub(super) struct InvoicedDocument {
    pub event_id: Uuid,
    pub tenant_id: Uuid,
    pub invoice_id: Uuid,
    /// Only the lines that bill a sales order line.
    pub lines: Vec<FulfilledLine>,
}

impl InvoicedDocument {
    /// Reads the envelope. `None` when it can never be applied (no readable data, event id,
    /// tenant or invoice id), so it must not be redelivered. A line that bills no sales order
    /// line is left out, and so is one that cannot be read or has no positive quantity.
    pub(super) fn read(event: &EventEnvelope) -> Option<Self> {
        let Ok(data) = serde_json::from_value::<Invoice>(event.data.clone()) else {
            tracing::warn!(event_id = %event.id, event_type = %event.event_type, "invoice event has no readable data; dropped");
            return None;
        };
        let uuid = |value: Option<&str>| value.and_then(|v| Uuid::parse_str(v).ok());
        let tenant = data.tenant_id.as_deref().or(event.tenant_id.as_deref());
        let (Some(event_id), Some(tenant_id), Some(invoice_id), Some(billed)) = (
            uuid(Some(&event.id)),
            uuid(tenant),
            uuid(data.id.as_deref()),
            data.lines,
        ) else {
            tracing::warn!(event_id = %event.id, event_type = %event.event_type, "invoice event lacks its ids or lines; dropped");
            return None;
        };
        let lines = billed
            .iter()
            .filter(|line| line.sales_order_line_id.is_some())
            .filter_map(|line| {
                let read = invoiced(line);
                if read.is_none() {
                    tracing::warn!(%event_id, "invoice event has an unreadable line; left out");
                }
                read
            })
            .collect();
        Some(Self {
            event_id,
            tenant_id,
            invoice_id,
            lines,
        })
    }
}

fn invoiced(line: &InvoiceLine) -> Option<FulfilledLine> {
    let uuid = |value: Option<&str>| value.and_then(|v| Uuid::parse_str(v).ok());
    Some(FulfilledLine {
        order_id: uuid(line.sales_order_id.as_deref())?,
        order_line_id: uuid(line.sales_order_line_id.as_deref())?,
        quantity: parse_amount(line.quantity.as_deref()?).filter(|quantity| !quantity.is_zero())?,
    })
}
