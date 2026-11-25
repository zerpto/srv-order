use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::transition::transition;
use crate::models::purchase_orders::Action;

/// `POST /v1/purchasing/orders/{id}/submit`: send a draft for approval.
///
/// # Errors
///
/// `403` without the permission to manage purchasing, `404` for an unknown order, `409` when the order is
/// not a draft, `422` when it has no lines, `503` when IAM cannot say whether an approval is needed (the
/// order stays a draft).
#[debug_handler]
pub async fn submit(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    transition(&ctx, &session, &headers, &id, Action::Submit).await
}
