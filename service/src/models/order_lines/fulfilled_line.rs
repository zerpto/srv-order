use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// What a posted goods receipt or delivery moved, or an invoice billed, of one order line.
#[derive(Debug, Clone, Copy)]
pub struct FulfilledLine {
    pub order_id: Uuid,
    pub order_line_id: Uuid,
    pub quantity: Decimal,
}
