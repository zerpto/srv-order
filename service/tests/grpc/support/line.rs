use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_order::models::order_lines::PricedLine;

/// A checked line of `quantity` units at `unit_price`, without tax.
pub fn line(
    item_id: Option<Uuid>,
    description: &str,
    quantity: i64,
    unit_price: i64,
) -> PricedLine {
    let (quantity, unit_price) = (Decimal::from(quantity), Decimal::from(unit_price));
    PricedLine {
        item_id,
        account_id: Uuid::from_u128(0xacc),
        description: description.to_string(),
        quantity,
        unit_price,
        subtotal: quantity * unit_price,
        tax: Decimal::ZERO,
    }
}
