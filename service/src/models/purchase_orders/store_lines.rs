use loco_rs::prelude::*;

use super::Model;
use crate::models::{order_lines::PricedLine, purchase_order_lines};

impl Model {
    /// Inserts the order's lines in the order given.
    pub(super) async fn store_lines<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        order_id: Uuid,
        lines: &[PricedLine],
    ) -> Result<(), DbErr> {
        for (position, line) in (1_i64..).zip(lines) {
            purchase_order_lines::ActiveModel {
                tenant_id: ActiveValue::set(tenant_id),
                purchase_order_id: ActiveValue::set(order_id),
                position: ActiveValue::set(position),
                item_id: ActiveValue::set(line.item_id),
                account_id: ActiveValue::set(line.account_id),
                description: ActiveValue::set(line.description.clone()),
                quantity: ActiveValue::set(line.quantity),
                unit_price: ActiveValue::set(line.unit_price),
                line_subtotal: ActiveValue::set(line.subtotal),
                line_tax: ActiveValue::set(line.tax),
                line_total: ActiveValue::set(line.subtotal + line.tax),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
        Ok(())
    }
}
