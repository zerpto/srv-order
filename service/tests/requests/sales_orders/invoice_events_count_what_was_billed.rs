use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{
    app::App,
    events::{ArInvoicePostedHandler, ArInvoiceVoidedHandler, DeliveryPostedHandler},
    http::IdKind,
};

use crate::requests::support::{call, hand, invoiced, plain, posted, token_for, Fixture, Stubs};

use super::act::act;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn invoice_events_count_what_was_billed() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        stubs.set_on_hand("10.00");
        let so = create(&request, &token, order_body(Fixture::Item, "8")).await;
        assert_eq!(act(&request, &token, &so, "confirm").await.0, 200);
        let path = format!("/v1/sales/orders/{}", so["id"].as_str().unwrap());
        let order = plain(IdKind::SalesOrder, &so["id"]);
        let line = plain(IdKind::SalesOrderLine, &so["lines"][0]["id"]);
        let show =
            || async { call(&request, "GET", &path, &token, None, None).await.1["data"].clone() };
        let posting = "ar_invoice.posted";
        let voiding = "ar_invoice.voided";

        // Redelivered, and published again under another event id: counted once.
        let first = Uuid::now_v7();
        let event = invoiced(posting, tenant, first, order, &[(line, "5.00")]);
        hand(&ArInvoicePostedHandler, &ctx, event.clone()).await;
        hand(&ArInvoicePostedHandler, &ctx, event).await;
        let again = invoiced(posting, tenant, first, order, &[(line, "5.00")]);
        hand(&ArInvoicePostedHandler, &ctx, again).await;
        let shown = show().await;
        assert_eq!(shown["lines"][0]["invoiced_quantity"], "5.00");
        assert_eq!(shown["status"], "confirmed");

        // Invoiced in full before the delivery is consumed: `invoiced` once both are.
        let second = Uuid::now_v7();
        let rest = invoiced(posting, tenant, second, order, &[(line, "3.00")]);
        hand(&ArInvoicePostedHandler, &ctx, rest).await;
        assert_eq!(show().await["status"], "confirmed");
        let delivery = posted("delivery.posted", tenant, order, &[(line, "8.00")]);
        hand(&DeliveryPostedHandler, &ctx, delivery).await;
        let shown = show().await;
        assert_eq!(shown["lines"][0]["invoiced_quantity"], "8.00");
        assert_eq!(shown["status"], "invoiced");
        assert_eq!(act(&request, &token, &so, "cancel").await.0, 409);

        // A void takes the invoice back, once.
        let void = invoiced(voiding, tenant, second, order, &[(line, "3.00")]);
        hand(&ArInvoiceVoidedHandler, &ctx, void.clone()).await;
        hand(&ArInvoiceVoidedHandler, &ctx, void).await;
        let again = invoiced(voiding, tenant, second, order, &[(line, "3.00")]);
        hand(&ArInvoiceVoidedHandler, &ctx, again).await;
        let shown = show().await;
        assert_eq!(shown["lines"][0]["invoiced_quantity"], "5.00");
        assert_eq!(shown["status"], "delivered");

        // A void that arrives before its posting leaves both without effect.
        let third = Uuid::now_v7();
        let void = invoiced(voiding, tenant, third, order, &[(line, "3.00")]);
        hand(&ArInvoiceVoidedHandler, &ctx, void).await;
        let late = invoiced(posting, tenant, third, order, &[(line, "3.00")]);
        hand(&ArInvoicePostedHandler, &ctx, late).await;
        let shown = show().await;
        assert_eq!(shown["lines"][0]["invoiced_quantity"], "5.00");
        assert_eq!(shown["status"], "delivered");
    })
    .await;
}
