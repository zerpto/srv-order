use axum::middleware::from_fn;
use loco_rs::prelude::*;
use zerpto_core::http::problem::with_request_id;

use super::controllers::{purchase_orders, sales_orders};

/// Every `/v1` route group of this service.
///
/// Mounted in `App::routes` with
/// `AppRoutes::add_routes`. A group has one prefix, so each controller gets its
/// own `Routes` here, with the request-id layer so errors quote it.
///
/// Health checks are not here: Loco's `/_health`, `/_ping` and `/_readiness`
/// are mounted by `AppRoutes::with_default_routes()`.
pub fn routes() -> Vec<Routes> {
    vec![
        Routes::new()
            .prefix("/v1/purchasing/orders")
            .add(
                "/",
                get(purchase_orders::list).post(purchase_orders::create),
            )
            .add(
                "/{id}",
                get(purchase_orders::show).patch(purchase_orders::update),
            )
            .add("/{id}/submit", post(purchase_orders::submit))
            .add("/{id}/cancel", post(purchase_orders::cancel))
            .add("/{id}/close", post(purchase_orders::close))
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/sales/orders")
            .add("/", get(sales_orders::list).post(sales_orders::create))
            .add("/{id}", get(sales_orders::show).patch(sales_orders::update))
            .add("/{id}/confirm", post(sales_orders::confirm))
            .add("/{id}/cancel", post(sales_orders::cancel))
            .layer(from_fn(with_request_id)),
    ]
}
