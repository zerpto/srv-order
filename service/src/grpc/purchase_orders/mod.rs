//! Serves `zerpto.order.v1.PurchaseOrders` (read by fulfillment).

mod describe_line_ref;
mod describe_order;
mod purchase_orders_service;
mod wire_status;

pub use purchase_orders_service::{PurchaseOrdersService, MAX_LINE_IDS, MAX_ORDER_IDS};
pub use wire_status::wire_status;
