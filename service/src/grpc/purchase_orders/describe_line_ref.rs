use tonic::Status;
use zerpto_core::helpers::format_amount;
use zerpto_proto::order::v1::PurchaseOrderLineRef;

use super::wire_status::wire_status;
use crate::models::{purchase_order_lines, purchase_orders};

/// A stored line and its order as `BatchGetPurchaseOrderLines` answers them.
///
/// # Errors
///
/// `INTERNAL` when the order's status is unknown.
pub fn describe_line_ref(
    line: purchase_order_lines::Model,
    order: &purchase_orders::Model,
) -> Result<PurchaseOrderLineRef, Status> {
    Ok(PurchaseOrderLineRef {
        line_id: line.id.to_string(),
        purchase_order_id: order.id.to_string(),
        status: wire_status(&order.status)?.into(),
        vendor_id: order.vendor_id.to_string(),
        item_id: line.item_id.map(|id| id.to_string()),
        quantity: format_amount(&line.quantity),
        line_subtotal: format_amount(&line.line_subtotal),
        currency: order.currency.clone(),
        unit_price: format_amount(&line.unit_price),
        account_id: line.account_id.to_string(),
        description: line.description,
    })
}
