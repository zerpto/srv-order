use sea_orm::prelude::Decimal;

/// A line of an order as the client sends it, already checked for shape.
#[derive(Debug, Clone)]
pub struct NewLine {
    /// API ids.
    pub item_id: Option<String>,
    pub tax_rate_id: Option<String>,
    pub account_id: Option<String>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
}
