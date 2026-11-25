use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, events::DeliveryPostedHandler, http::IdKind};

use crate::requests::support::{call, hand, plain, posted, token_for, Fixture, Stubs};

use super::act::act;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn delivery_posted_counts_what_left() {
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

        let event = posted("delivery.posted", tenant, order, &[(line, "5.00")]);
        hand(&DeliveryPostedHandler, &ctx, event.clone()).await;
        hand(&DeliveryPostedHandler, &ctx, event).await;
        let shown = show().await;
        assert_eq!(shown["status"], "partially_delivered");
        assert_eq!(shown["lines"][0]["delivered_quantity"], "5.00");
        let (status, resp) = act(&request, &token, &so, "cancel").await;
        assert_eq!(status, 409, "{resp}");

        // 5 left the warehouse (5 on hand), 3 are still owed: 2 can be promised.
        stubs.set_on_hand("5.00");
        let too_many = create(&request, &token, order_body(Fixture::Item, "3")).await;
        assert_eq!(act(&request, &token, &too_many, "confirm").await.0, 422);
        let fits = create(&request, &token, order_body(Fixture::Item, "2")).await;
        assert_eq!(act(&request, &token, &fits, "confirm").await.0, 200);

        let rest = posted("delivery.posted", tenant, order, &[(line, "3.00")]);
        hand(&DeliveryPostedHandler, &ctx, rest).await;
        let shown = show().await;
        assert_eq!(shown["status"], "delivered");
        assert_eq!(shown["lines"][0]["delivered_quantity"], "8.00");
        assert_eq!(act(&request, &token, &so, "cancel").await.0, 409);
    })
    .await;
}
