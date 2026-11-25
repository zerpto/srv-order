//! Responses of the `/v1/sales/orders` endpoints.

mod sales_order;
mod sales_order_line;

pub use sales_order::SalesOrder;
pub use sales_order_line::SalesOrderLine;
