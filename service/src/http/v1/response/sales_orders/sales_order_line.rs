use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use crate::{http::IdKind, models::sales_orders::LineDetail};

/// A line of a sales order, with how much has been delivered and invoiced.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct SalesOrderLine {
    pub id: String,
    pub item_id: Option<String>,
    pub receipt_line_id: Option<String>,
    pub description: String,
    pub quantity: String,
    pub unit_price: String,
    pub tax_rate_id: Option<String>,
    pub account_id: String,
    pub line_subtotal: String,
    pub line_tax: String,
    pub line_total: String,
    pub delivered_quantity: String,
    pub invoiced_quantity: String,
}

impl From<LineDetail> for SalesOrderLine {
    fn from(detail: LineDetail) -> Self {
        let line = detail.line;
        Self {
            id: IdKind::SalesOrderLine.ids().encode(&line.id),
            item_id: line.item_id.map(|id| IdKind::Item.ids().encode(&id)),
            // Only bill lines have one.
            receipt_line_id: None,
            description: line.description,
            quantity: format_amount(&line.quantity),
            unit_price: format_amount(&line.unit_price),
            // There are no tax rates yet.
            tax_rate_id: None,
            account_id: IdKind::Account.ids().encode(&line.account_id),
            line_subtotal: format_amount(&line.line_subtotal),
            line_tax: format_amount(&line.line_tax),
            line_total: format_amount(&line.line_total),
            delivered_quantity: format_amount(&detail.delivered_quantity),
            invoiced_quantity: format_amount(&detail.invoiced_quantity),
        }
    }
}
