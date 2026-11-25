use tonic::Status;
use zerpto_proto::order::v1::SalesOrderStatus;

use crate::models::sales_orders;

/// A stored sales order status as the contract writes it.
///
/// # Errors
///
/// `INTERNAL` for a stored value no code writes: the contract forbids sending
/// `SALES_ORDER_STATUS_UNSPECIFIED`.
pub fn wire_status(stored: &str) -> Result<SalesOrderStatus, Status> {
    use sales_orders::Status as Stored;

    let Some(status) = Stored::parse(stored) else {
        tracing::error!(status = stored, "sales order with an unknown status");
        return Err(Status::internal("A sales order has an unknown status."));
    };
    Ok(match status {
        Stored::Draft => SalesOrderStatus::Draft,
        Stored::Confirmed => SalesOrderStatus::Confirmed,
        Stored::PartiallyDelivered => SalesOrderStatus::PartiallyDelivered,
        Stored::Delivered => SalesOrderStatus::Delivered,
        Stored::Invoiced => SalesOrderStatus::Invoiced,
        Stored::Cancelled => SalesOrderStatus::Cancelled,
    })
}
