use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::respond::respond;
use crate::{
    http::{
        v1::{controllers::Access, requests::purchase_orders::CreateOrderRequest},
        IdKind,
    },
    models::purchase_orders::Model,
};

/// `POST /v1/purchasing/orders`: create a draft. With an `Idempotency-Key`, a retry returns
/// the same order.
///
/// # Errors
///
/// `403` without the permission to manage purchasing, `422` for invalid input, an unknown or archived
/// vendor, or a line that is refused, `503` when a permission, vendor, item, account or currency check
/// cannot be answered.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateOrderRequest>,
) -> ApiResult {
    let tenant_id = Access::PurchasingManage.require(&session, &ctx).await?;
    let new = body.into_domain()?;

    let key = IdempotencyKey::from_headers(&headers, "purchase-orders", &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Some(id) = IdKind::PurchaseOrder.ids().parse(&id) {
                if let Some(order) = Model::find_for_tenant(&ctx.db, tenant_id, id).await? {
                    return respond(&ctx, StatusCode::CREATED, order).await;
                }
            }
        }
    }

    // The peers are asked before the transaction opens.
    let checked = new.check(&ctx, tenant_id).await?;
    let order = Model::create(&ctx.db, tenant_id, &checked).await?;
    if let Some(key) = &key {
        key.remember(&ctx, &IdKind::PurchaseOrder.ids().encode(&order.id))
            .await?;
    }
    respond(&ctx, StatusCode::CREATED, order).await
}
