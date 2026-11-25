use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, events::ArInvoicePostedHandler, http::IdKind};

use crate::requests::support::{call, hand, invoiced, plain, token_for, Fixture, Stubs};

use super::act::act;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn invoice_events_tolerate_what_they_cannot_apply() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        stubs.set_on_hand("10.00");
        let so = create(&request, &token, order_body(Fixture::Item, "8")).await;
        let path = format!("/v1/sales/orders/{}", so["id"].as_str().unwrap());
        let order = plain(IdKind::SalesOrder, &so["id"]);
        let line = plain(IdKind::SalesOrderLine, &so["lines"][0]["id"]);
        let show =
            || async { call(&request, "GET", &path, &token, None, None).await.1["data"].clone() };
        assert_eq!(act(&request, &token, &so, "confirm").await.0, 200);

        // Another tenant, an unknown order, an unknown line, a bad quantity and
        // an unreadable body change nothing and are not retried.
        let posting = "ar_invoice.posted";
        for event in [
            invoiced(
                posting,
                Uuid::now_v7(),
                Uuid::now_v7(),
                order,
                &[(line, "1.00")],
            ),
            invoiced(
                posting,
                tenant,
                Uuid::now_v7(),
                Uuid::now_v7(),
                &[(line, "1.00")],
            ),
            invoiced(
                posting,
                tenant,
                Uuid::now_v7(),
                order,
                &[(Uuid::now_v7(), "1.00")],
            ),
            invoiced(posting, tenant, Uuid::now_v7(), order, &[(line, "-1.00")]),
        ] {
            hand(&ArInvoicePostedHandler, &ctx, event).await;
        }
        let mut broken = invoiced(posting, tenant, Uuid::now_v7(), order, &[]);
        broken.data = json!({"lines": "none"});
        hand(&ArInvoicePostedHandler, &ctx, broken).await;
        let shown = show().await;
        assert_eq!(shown["status"], "confirmed");
        assert_eq!(shown["lines"][0]["invoiced_quantity"], "0.00");
    })
    .await;
}
