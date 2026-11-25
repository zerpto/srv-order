use sea_orm::prelude::Decimal;

use crate::models::purchase_order_lines;

/// A line with how far it has come.
#[derive(Debug)]
pub struct LineDetail {
    pub line: purchase_order_lines::Model,
    /// Posted receipts, as `goods_receipt.posted` reported them. Returns are not
    /// counted yet.
    pub received_quantity: Decimal,
    /// On bills that are not void. Invoicing data: zero until it exists.
    pub billed_quantity: Decimal,
}
