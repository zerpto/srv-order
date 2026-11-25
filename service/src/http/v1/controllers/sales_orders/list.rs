use axum::http::{StatusCode, Uri};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{PageListMeta, PagePagination},
        paging::Paging,
        problem::ApiResult,
        session::CurrentSession,
    },
};

use crate::{
    http::v1::{
        controllers::Access, requests::sales_orders::ListQuery, response::sales_orders::SalesOrder,
    },
    models::sales_orders::Model,
};

/// `GET /v1/sales/orders`: newest first, with lines.
///
/// # Errors
///
/// `403` without the permission to read sales, `400` for a bad filter or page.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = Access::SalesRead.require(&session, &ctx).await?;
    let pagination = paging.resolve()?;
    let (filter, sort) = query.into_domain()?;
    let page = Model::list_for_tenant(&ctx.db, tenant_id, &filter, sort, &pagination).await?;
    let orders: Vec<SalesOrder> = Model::details(&ctx.db, tenant_id, page.page)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    Ok(json(
        StatusCode::OK,
        orders,
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}
