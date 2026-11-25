use std::collections::HashMap;

use loco_rs::prelude::*;

use super::{Detail, LineDetail, Model};
use crate::models::sales_order_lines::{Column, Entity as Lines};

impl Model {
    /// Loads the lines of each of the tenant's orders, in the order given.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        orders: Vec<Self>,
    ) -> ModelResult<Vec<Detail>> {
        if orders.is_empty() {
            return Ok(Vec::new());
        }
        let order_ids: Vec<Uuid> = orders.iter().map(|o| o.id).collect();
        let stored = Lines::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::SalesOrderId.is_in(order_ids))
            .order_by_asc(Column::SalesOrderId)
            .order_by_asc(Column::Position)
            .all(db)
            .await?;

        let mut lines: HashMap<Uuid, Vec<LineDetail>> = HashMap::new();
        for line in stored {
            lines
                .entry(line.sales_order_id)
                .or_default()
                .push(LineDetail {
                    delivered_quantity: line.delivered_quantity,
                    invoiced_quantity: line.invoiced_quantity,
                    line,
                });
        }
        Ok(orders
            .into_iter()
            .map(|order| Detail {
                // TODO(quotation): set once quotations convert into orders.
                quotation_id: None,
                lines: lines.remove(&order.id).unwrap_or_default(),
                order,
            })
            .collect())
    }

    /// [`Model::details`] of one order.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn detail<C: ConnectionTrait>(db: &C, order: Self) -> ModelResult<Detail> {
        Self::details(db, order.tenant_id, vec![order])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ModelError::msg("the order was not stored"))
    }
}
