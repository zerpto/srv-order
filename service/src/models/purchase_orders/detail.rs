use sea_orm::prelude::Decimal;

use super::{LineDetail, Model};

/// An order with what an API response needs.
#[derive(Debug)]
pub struct Detail {
    pub order: Model,
    /// Paid ahead against the order, and how much of it no bill has used.
    /// Payment data: zero until the payment service exists.
    pub down_payment_paid: Decimal,
    pub down_payment_balance: Decimal,
    pub lines: Vec<LineDetail>,
}
