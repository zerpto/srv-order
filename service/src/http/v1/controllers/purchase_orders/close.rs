use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::transition::transition;
use crate::models::purchase_orders::Action;

/// `POST /v1/purchasing/orders/{id}/close`: close an order that will not be
/// completed.
///
/// # Errors
///
/// `403` without the permission to manage purchasing, `404` for an unknown order, `409` when the order
/// cannot be closed or the `Idempotency-Key` is reused, `503` when the permission cannot be checked.
#[debug_handler]
pub async fn close(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    transition(&ctx, &session, &headers, &id, Action::Close).await
}
