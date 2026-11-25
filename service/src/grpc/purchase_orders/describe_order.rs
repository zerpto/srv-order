use std::time::SystemTime;

use tonic::Status;
use zerpto_core::helpers::format_amount;
use zerpto_proto::order::v1::{PurchaseOrder, PurchaseOrderLine};

use super::wire_status::wire_status;
use crate::models::purchase_orders::Detail;

/// A stored order with its lines as `BatchGetPurchaseOrders` answers it. Same
/// facts as the `/v1` response, with plain UUIDs.
///
/// # Errors
///
/// `INTERNAL` when the order's status is unknown.
pub fn describe_order(detail: Detail) -> Result<PurchaseOrder, Status> {
    let order = detail.order;
    Ok(PurchaseOrder {
        purchase_order_id: order.id.to_string(),
        number: order.number,
        vendor_id: order.vendor_id.to_string(),
        status: wire_status(&order.status)?.into(),
        order_date: order.order_date.format("%Y-%m-%d").to_string(),
        expected_date: order
            .expected_date
            .map(|date| date.format("%Y-%m-%d").to_string()),
        currency: order.currency,
        notes: order.notes,
        lines: detail
            .lines
            .into_iter()
            .map(|detail| {
                let line = detail.line;
                PurchaseOrderLine {
                    line_id: line.id.to_string(),
                    item_id: line.item_id.map(|id| id.to_string()),
                    description: line.description,
                    quantity: format_amount(&line.quantity),
                    unit_price: format_amount(&line.unit_price),
                    // There are no tax rates yet.
                    tax_rate_id: None,
                    account_id: line.account_id.to_string(),
                    line_subtotal: format_amount(&line.line_subtotal),
                    line_tax: format_amount(&line.line_tax),
                    line_total: format_amount(&line.line_total),
                    received_quantity: format_amount(&detail.received_quantity),
                    billed_quantity: format_amount(&detail.billed_quantity),
                }
            })
            .collect(),
        subtotal: format_amount(&order.subtotal),
        tax_total: format_amount(&order.tax_total),
        total: format_amount(&order.total),
        down_payment_paid: format_amount(&detail.down_payment_paid),
        down_payment_balance: format_amount(&detail.down_payment_balance),
        approval_id: order.approval_id.map(|id| id.to_string()),
        // TODO(quotation): set once an RFQ can be converted into an order.
        rfq_id: None,
        created_at: Some(SystemTime::from(order.created_at).into()),
        updated_at: Some(SystemTime::from(order.updated_at).into()),
    })
}
