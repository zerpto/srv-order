use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::transition::transition;
use crate::models::purchase_orders::Action;

/// `POST /v1/purchasing/orders/{id}/close`: close an order that will not be
/// completed.
#[debug_handler]
pub async fn close(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    transition(&ctx, &session, &headers, &id, Action::Close).await
}
