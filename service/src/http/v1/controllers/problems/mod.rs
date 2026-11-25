//! How a refused request answers: one `From` per domain error, so handlers and
//! checks use `?`. The code is logged, not sent; clients go by the status.

mod line_error;
mod purchase_order_error;
mod sales_order_error;
