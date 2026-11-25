use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::transition::transition;
use crate::models::purchase_orders::Action;

/// `POST /v1/purchasing/orders/{id}/cancel`: cancel an order nothing was
/// received against.
///
/// # Errors
///
/// `403` without the permission to manage purchasing, `404` for an unknown order, `409` when the order
/// cannot be cancelled (goods were received, or it is not open) or the `Idempotency-Key` is reused, `503` when
/// the permission cannot be checked.
#[debug_handler]
pub async fn cancel(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    transition(&ctx, &session, &headers, &id, Action::Cancel).await
}
