use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::{http::v1::controllers::Access, models::sales_orders::StockCheck};

/// `POST /v1/sales/orders/{id}/confirm`: commit a draft to the customer. With
/// an `Idempotency-Key`, a retry returns the order as it is.
#[debug_handler]
pub async fn confirm(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::SalesManage.require(&session, &ctx).await?;
    let order = find(&ctx, tenant_id, &id).await?;

    let key = IdempotencyKey::from_headers(
        &headers,
        &format!("sales-order-confirm:{}", order.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(&ctx).await?.is_some() {
            return respond(&ctx, StatusCode::OK, order).await;
        }
    }

    // Inventory is asked before the transaction opens.
    let stock = StockCheck::fetch(&ctx, &order).await?;
    let order = order.confirm(&ctx.db, &stock).await??;
    if let Some(key) = &key {
        key.remember(&ctx, &order.id.to_string()).await?;
    }
    respond(&ctx, StatusCode::OK, order).await
}
