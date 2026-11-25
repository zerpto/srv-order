//! `/v1` request bodies and queries. Rules go on the fields; `ValidatedJson`
//! checks them before the handler runs, and `into_domain` parses the checked
//! body into what the models take.

mod order_line_request;
mod parse_date;
pub mod purchase_orders;
pub mod rules;
pub mod sales_orders;

pub use order_line_request::OrderLineRequest;
