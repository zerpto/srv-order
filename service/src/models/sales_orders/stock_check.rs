use std::collections::{BTreeSet, HashMap};

use loco_rs::{app::AppContext, prelude::*};
use sea_orm::prelude::Decimal;
use zerpto_core::http::problem::Problem;

use super::{Model, OrderError, Status};
use crate::{
    grpc::peers,
    models::{order_lines::LineError, sales_order_lines},
};

/// What inventory said about an order's items, asked before the transaction
/// that confirms the order.
#[derive(Debug, Default)]
pub struct StockCheck {
    /// Every item asked about.
    pub items: BTreeSet<Uuid>,
    /// The quantity on hand of each stocked one.
    pub on_hand: HashMap<Uuid, Decimal>,
}

impl StockCheck {
    /// Asks inventory which of the order's items are stocked and how much of
    /// them is on hand. Calls peers, so never run it inside a database
    /// transaction.
    ///
    /// # Errors
    ///
    /// `409` when the order is not a draft, `422 order_has_no_lines` or
    /// `unknown_item`, `503 inventory_unavailable`.
    pub async fn fetch(ctx: &AppContext, order: &Model) -> Result<Self, Problem> {
        if order.status != Status::Draft.as_str() {
            return Err(OrderError::NotConfirmable.into());
        }
        let lines = sales_order_lines::Entity::find()
            .filter(sales_order_lines::Column::TenantId.eq(order.tenant_id))
            .filter(sales_order_lines::Column::SalesOrderId.eq(order.id))
            .all(&ctx.db)
            .await?;
        if lines.is_empty() {
            return Err(OrderError::HasNoLines.into());
        }
        let items: BTreeSet<Uuid> = lines.iter().filter_map(|line| line.item_id).collect();
        let ids: Vec<Uuid> = items.iter().copied().collect();
        let known = peers::items(ctx, order.tenant_id, &ids).await?;
        let mut stocked = Vec::new();
        for id in ids {
            // An item inventory no longer knows cannot be shown to be free of
            // stock, so it is refused.
            if known.get(&id).ok_or(LineError::UnknownItem)?.is_stocked {
                stocked.push(id);
            }
        }
        let found = peers::stock_on_hand(ctx, order.tenant_id, &stocked).await?;
        let on_hand = stocked
            .into_iter()
            .map(|id| (id, found.get(&id).copied().unwrap_or_default()))
            .collect();
        Ok(Self { items, on_hand })
    }
}
