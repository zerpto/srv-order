use tonic::Status;
use zerpto_proto::order::v1::PurchaseOrderStatus;

use crate::models::purchase_orders;

/// A stored purchase order status as the contract writes it.
///
/// # Errors
///
/// `INTERNAL` for a stored value no code writes: the contract forbids sending
/// `PURCHASE_ORDER_STATUS_UNSPECIFIED`.
pub fn wire_status(stored: &str) -> Result<PurchaseOrderStatus, Status> {
    use purchase_orders::Status as Stored;

    let Some(status) = Stored::parse(stored) else {
        tracing::error!(status = stored, "purchase order with an unknown status");
        return Err(Status::internal("A purchase order has an unknown status."));
    };
    Ok(match status {
        Stored::Draft => PurchaseOrderStatus::Draft,
        Stored::PendingApproval => PurchaseOrderStatus::PendingApproval,
        Stored::Approved => PurchaseOrderStatus::Approved,
        Stored::PartiallyReceived => PurchaseOrderStatus::PartiallyReceived,
        Stored::Received => PurchaseOrderStatus::Received,
        Stored::Closed => PurchaseOrderStatus::Closed,
        Stored::Cancelled => PurchaseOrderStatus::Cancelled,
    })
}
