use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult},
};

use crate::{http::v1::response::purchase_orders::PurchaseOrder, models::purchase_orders::Model};

/// One order with its lines.
pub(super) async fn respond(ctx: &AppContext, status: StatusCode, order: Model) -> ApiResult {
    let detail = Model::detail(&ctx.db, order).await?;
    Ok(json(
        status,
        PurchaseOrder::from(detail),
        EmptyMeta::default(),
    ))
}
