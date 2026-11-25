//! This service's models.
//!
//! Every table has a single `id` primary key, a `UUIDv7`
//! generated in `ActiveModelBehavior::before_save`; the pattern is in
//! `zerpto_core::events::outbox` (`entity.rs` and `model.rs`). Other services'
//! records (vendors, customers, items, accounts) are plain UUID columns,
//! checked over gRPC (`grpc::peers`).

pub mod _entities;
pub mod counted_invoices;
pub mod handled_events;
pub mod order_lines;
pub mod purchase_order_lines;
pub mod purchase_orders;
pub mod sales_order_lines;
pub mod sales_orders;
mod sort;
mod sort_field;

pub use sort::Sort;
pub use sort_field::SortField;
