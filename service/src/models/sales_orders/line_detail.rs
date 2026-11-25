use sea_orm::prelude::Decimal;

use crate::models::sales_order_lines;

/// A line with how far it has come.
#[derive(Debug)]
pub struct LineDetail {
    pub line: sales_order_lines::Model,
    /// On posted deliveries, as `delivery.posted` reported them.
    pub delivered_quantity: Decimal,
    /// On posted invoices that are not void, as `ar_invoice.posted` and `ar_invoice.voided`
    /// reported them.
    pub invoiced_quantity: Decimal,
}
