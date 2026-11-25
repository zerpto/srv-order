use std::collections::HashMap;

use loco_rs::prelude::*;

use super::Model;
use crate::models::purchase_order_lines::{self, Column as LineColumn, Entity as Lines};

impl Model {
    /// The tenant's order lines among `line_ids`, each with its order. A line
    /// the tenant does not have is left out. Reads live data and locks nothing.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn lines_with_orders<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        line_ids: Vec<Uuid>,
    ) -> ModelResult<Vec<(purchase_order_lines::Model, Self)>> {
        if line_ids.is_empty() {
            return Ok(Vec::new());
        }
        let lines = Lines::find()
            .filter(LineColumn::TenantId.eq(tenant_id))
            .filter(LineColumn::Id.is_in(line_ids))
            .order_by_asc(LineColumn::PurchaseOrderId)
            .order_by_asc(LineColumn::Position)
            .all(db)
            .await?;
        let mut order_ids: Vec<Uuid> = lines.iter().map(|l| l.purchase_order_id).collect();
        order_ids.dedup();
        let orders: HashMap<Uuid, Self> = Self::find_many_for_tenant(db, tenant_id, order_ids)
            .await?
            .into_iter()
            .map(|order| (order.id, order))
            .collect();
        Ok(lines
            .into_iter()
            .filter_map(|line| {
                let order = orders.get(&line.purchase_order_id)?.clone();
                Some((line, order))
            })
            .collect())
    }
}
