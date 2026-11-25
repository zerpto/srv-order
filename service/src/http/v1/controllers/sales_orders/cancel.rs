use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `POST /v1/sales/orders/{id}/cancel`: drop an order nothing was delivered
/// against. With an `Idempotency-Key`, a retry returns the order as it is.
///
/// # Errors
///
/// `403` without the permission to manage sales, `404` for an unknown order, `409` when the order is already
/// cancelled or has deliveries, `503` when the permission cannot be checked.
#[debug_handler]
pub async fn cancel(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::SalesManage.require(&session, &ctx).await?;
    let order = find(&ctx, tenant_id, &id).await?;

    let key = IdempotencyKey::from_headers(
        &headers,
        &format!("sales-order-cancel:{}", order.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(&ctx).await?.is_some() {
            return respond(&ctx, StatusCode::OK, order).await;
        }
    }

    let order = order.cancel(&ctx.db).await??;
    if let Some(key) = &key {
        key.remember(&ctx, &order.id.to_string()).await?;
    }
    respond(&ctx, StatusCode::OK, order).await
}
