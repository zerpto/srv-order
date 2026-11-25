use tonic::Status;
use zerpto_core::helpers::format_amount;
use zerpto_proto::order::v1::{SalesOrder, SalesOrderLine};

use super::wire_status::wire_status;
use crate::models::sales_orders::Detail;

/// A stored order with its lines, in position order, as `GetSalesOrder`
/// answers it.
///
/// # Errors
///
/// `INTERNAL` when the order's status is unknown.
pub fn describe_order(detail: Detail) -> Result<SalesOrder, Status> {
    Ok(SalesOrder {
        sales_order_id: detail.order.id.to_string(),
        status: wire_status(&detail.order.status)?.into(),
        lines: detail
            .lines
            .into_iter()
            .map(|detail| SalesOrderLine {
                line_id: detail.line.id.to_string(),
                item_id: detail.line.item_id.map(|id| id.to_string()),
                quantity: format_amount(&detail.line.quantity),
                description: detail.line.description,
                unit_price: format_amount(&detail.line.unit_price),
                account_id: detail.line.account_id.to_string(),
            })
            .collect(),
        customer_id: detail.order.customer_id.to_string(),
        currency: detail.order.currency,
        number: detail.order.number,
    })
}
