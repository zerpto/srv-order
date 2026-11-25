//! What this service consumes from other services' events, and what it publishes.
//!
//! The outbox
//! and the relay are in `zerpto_core::events`; publishers here only call `outbox::Model::enqueue`
//! inside the transaction of the change.

mod approval_decided;
mod ar_invoice_posted;
mod ar_invoice_voided;
mod delivery_posted;
mod goods_receipt_posted;
mod invoiced_document;
mod posted_document;
mod purchase_order_approved;
mod sales_order_confirmed;
pub mod subscriptions;

pub use approval_decided::ApprovalDecidedHandler;
pub use ar_invoice_posted::ArInvoicePostedHandler;
pub use ar_invoice_voided::ArInvoiceVoidedHandler;
pub use delivery_posted::DeliveryPostedHandler;
pub use goods_receipt_posted::GoodsReceiptPostedHandler;
pub use purchase_order_approved::purchase_order_approved;
pub use sales_order_confirmed::sales_order_confirmed;
