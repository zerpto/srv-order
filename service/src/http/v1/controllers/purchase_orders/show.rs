use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `GET /v1/purchasing/orders/{id}`
///
/// # Errors
///
/// `403` without the permission to read purchasing, `404` for an unknown order.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::PurchasingRead.require(&session, &ctx).await?;
    let order = find(&ctx, tenant_id, &id).await?;
    respond(&ctx, StatusCode::OK, order).await
}
