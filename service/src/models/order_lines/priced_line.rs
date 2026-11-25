use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// A checked line with its amounts.
#[derive(Debug, Clone)]
pub struct PricedLine {
    pub item_id: Option<Uuid>,
    pub account_id: Uuid,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
    pub tax: Decimal,
}
