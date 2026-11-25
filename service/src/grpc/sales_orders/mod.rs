//! Serves `zerpto.order.v1.SalesOrders` (read by fulfillment).

mod describe_order;
mod sales_orders_service;
mod wire_status;

pub use sales_orders_service::SalesOrdersService;
pub use wire_status::wire_status;
