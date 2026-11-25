use axum::http::{HeaderMap, StatusCode};
use loco_rs::app::AppContext;
use zerpto_core::http::{
    idempotency::IdempotencyKey,
    problem::{ApiResult, Problem},
    session::CurrentSession,
};

use super::{find::find, respond::respond};
use crate::{
    grpc::peers,
    http::{v1::controllers::Access, IdKind},
    models::purchase_orders::{Action, Model},
};

/// The moves of an order that need no body: they find the order, honour an
/// `Idempotency-Key` (a retry returns the order as it is), and perform
/// `action`.
pub(super) async fn transition(
    ctx: &AppContext,
    session: &CurrentSession,
    headers: &HeaderMap,
    id: &str,
    action: Action,
) -> ApiResult {
    let tenant_id = Access::PurchasingManage.require(session, ctx).await?;
    let order = find(ctx, tenant_id, id).await?;

    let key = IdempotencyKey::from_headers(
        headers,
        &format!("purchase-order-{}:{}", action.name(), order.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(ctx).await?.is_some() {
            return respond(ctx, StatusCode::OK, order).await;
        }
    }

    let order = match action {
        Action::Submit => submit(ctx, session, tenant_id, order).await?,
        _ => order.perform(&ctx.db, action).await??,
    };
    if let Some(key) = &key {
        key.remember(ctx, &order.id.to_string()).await?;
    }
    respond(ctx, StatusCode::OK, order).await
}

/// Submits a draft. Asks IAM whether an approval rule covers the order, before
/// any transaction and only for an order that can be submitted, so a refused
/// order opens no request. IAM out of reach is a `503`: the order stays a
/// draft rather than skipping its approval.
async fn submit(
    ctx: &AppContext,
    session: &CurrentSession,
    tenant_id: uuid::Uuid,
    order: Model,
) -> Result<Model, Problem> {
    order.check_submittable(&ctx.db).await??;
    let requested_by = IdKind::User.ids().parse(session.user_id()).ok_or_else(|| {
        Problem::unauthorized("invalid_token", "Missing, invalid or expired access token.")
    })?;
    let outcome = peers::request_approval(
        ctx,
        tenant_id,
        order.id,
        &order.number,
        &order.total,
        &order.currency,
        requested_by,
    )
    .await?;
    Ok(order.submit(&ctx.db, outcome).await??)
}
