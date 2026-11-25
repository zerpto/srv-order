//! The `counted_invoices` table: which of invoicing's invoices are counted against the sales
//! order lines, and which are voided. Only the id is kept; the invoice is invoicing's.

mod active_model_behavior;
mod count;
mod uncount;

pub use super::_entities::counted_invoices::{ActiveModel, Column, Entity, Model};
