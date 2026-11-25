use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::{find::find, respond::respond};
use crate::{
    http::v1::{controllers::Access, requests::purchase_orders::UpdateOrderRequest},
    models::purchase_orders::{OrderError, Status},
};

/// `PATCH /v1/purchasing/orders/{id}`: change a draft.
///
/// # Errors
///
/// `403` without the permission to manage purchasing, `404` for an unknown order, `409` when the order is
/// not a draft, `422` for invalid input or a refused vendor or line, `503` when a check cannot be answered.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateOrderRequest>,
) -> ApiResult {
    let tenant_id = Access::PurchasingManage.require(&session, &ctx).await?;
    let changes = body.into_domain()?;
    let order = find(&ctx, tenant_id, &id).await?;
    // Refuse before asking any peer; `apply` checks again under the row lock.
    if order.status != Status::Draft.as_str() {
        return Err(OrderError::NotEditable.into());
    }
    let checked = changes.check(&ctx, tenant_id).await?;
    let order = order.apply(&ctx.db, checked).await??;
    respond(&ctx, StatusCode::OK, order).await
}
