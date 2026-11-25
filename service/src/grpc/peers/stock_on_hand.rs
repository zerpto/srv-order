use std::collections::HashMap;

use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::inventory::v1::{stock_client::StockClient, BatchGetStockOnHandRequest};

use super::{Peer, PeerClients};

/// The quantity on hand of `item_ids` (no duplicates) over all warehouses,
/// from inventory. An item left out has none. Nothing is asked for an empty
/// list.
///
/// # Errors
///
/// `503 inventory_unavailable`.
pub async fn stock_on_hand(
    ctx: &AppContext,
    tenant_id: Uuid,
    item_ids: &[Uuid],
) -> Result<HashMap<Uuid, Decimal>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 500;

    let mut on_hand = HashMap::new();
    if item_ids.is_empty() {
        return Ok(on_hand);
    }
    let mut client = StockClient::new(PeerClients::require(ctx, Peer::Inventory)?.inventory);
    for batch in item_ids.chunks(BATCH) {
        let reply = client
            .batch_get_stock_on_hand(BatchGetStockOnHandRequest {
                tenant_id: tenant_id.to_string(),
                item_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Inventory.failed(&status))?
            .into_inner();
        for stock in reply.stock {
            let (Ok(item_id), Ok(quantity)) = (
                Uuid::parse_str(&stock.item_id),
                stock.quantity.parse::<Decimal>(),
            ) else {
                tracing::error!(item_id = %stock.item_id, "inventory sent malformed stock");
                return Err(Peer::Inventory.unavailable());
            };
            on_hand.insert(item_id, quantity);
        }
    }
    Ok(on_hand)
}
