use serde::Deserialize;
use uuid::Uuid;
use zerpto_core::{events::envelope::EventEnvelope, helpers::parse_amount};

use crate::models::order_lines::FulfilledLine;

/// What this service reads of fulfillment's `goods_receipt.posted` and
/// `delivery.posted`. Every field is optional and unknown ones are ignored: a
/// tolerant reader.
#[derive(Debug, Deserialize)]
struct Posted {
    tenant_id: Option<String>,
    lines: Option<Vec<PostedLine>>,
}

#[derive(Debug, Deserialize)]
struct PostedLine {
    order_id: Option<String>,
    order_line_id: Option<String>,
    quantity: Option<String>,
}

/// A posted document as this service counts it.
pub(super) struct PostedDocument {
    pub event_id: Uuid,
    pub tenant_id: Uuid,
    pub lines: Vec<FulfilledLine>,
}

impl PostedDocument {
    /// Reads the envelope. `None` when it can never be applied (no readable
    /// data, event id or tenant), so it must not be redelivered. A line that
    /// cannot be read, or has no positive quantity, is left out.
    pub(super) fn read(event: &EventEnvelope) -> Option<Self> {
        let Ok(data) = serde_json::from_value::<Posted>(event.data.clone()) else {
            tracing::warn!(event_id = %event.id, event_type = %event.event_type, "posted document has no readable data; dropped");
            return None;
        };
        let uuid = |value: Option<&str>| value.and_then(|v| Uuid::parse_str(v).ok());
        let tenant = data.tenant_id.as_deref().or(event.tenant_id.as_deref());
        let (Some(event_id), Some(tenant_id), Some(posted)) =
            (uuid(Some(&event.id)), uuid(tenant), data.lines)
        else {
            tracing::warn!(event_id = %event.id, event_type = %event.event_type, "posted document lacks its ids or lines; dropped");
            return None;
        };
        let lines = posted
            .iter()
            .filter_map(|line| {
                let read = fulfilled(line);
                if read.is_none() {
                    tracing::warn!(%event_id, "posted document has an unreadable line; left out");
                }
                read
            })
            .collect();
        Some(Self {
            event_id,
            tenant_id,
            lines,
        })
    }
}

fn fulfilled(line: &PostedLine) -> Option<FulfilledLine> {
    let uuid = |value: Option<&str>| value.and_then(|v| Uuid::parse_str(v).ok());
    Some(FulfilledLine {
        order_id: uuid(line.order_id.as_deref())?,
        order_line_id: uuid(line.order_line_id.as_deref())?,
        quantity: parse_amount(line.quantity.as_deref()?).filter(|quantity| !quantity.is_zero())?,
    })
}
