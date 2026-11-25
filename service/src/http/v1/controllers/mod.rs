//! `/v1` route handlers: parse, call a model method, render.

mod access;
mod problems;
pub mod purchase_orders;
pub mod sales_orders;

pub use access::Access;
