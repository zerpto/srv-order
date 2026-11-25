use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, events::GoodsReceiptPostedHandler, http::IdKind};

use crate::requests::support::{call, hand, plain, posted, token_for, Fixture, Stubs};

use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn goods_receipt_posted_tolerates_what_it_cannot_apply() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let po = create(&request, &token, order_body("2026-10-10")).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());
        call(
            &request,
            "POST",
            &format!("{path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        let order = plain(IdKind::PurchaseOrder, &po["id"]);
        let line = plain(IdKind::PurchaseOrderLine, &po["lines"][0]["id"]);
        let show =
            || async { call(&request, "GET", &path, &token, None, None).await.1["data"].clone() };

        // Another tenant, an unknown order, an unknown line, a bad quantity and
        // an unreadable body change nothing and are not retried.
        let receipt = "goods_receipt.posted";
        for event in [
            posted(receipt, Uuid::now_v7(), order, &[(line, "1.00")]),
            posted(receipt, tenant, Uuid::now_v7(), &[(line, "1.00")]),
            posted(receipt, tenant, order, &[(Uuid::now_v7(), "1.00")]),
            posted(receipt, tenant, order, &[(line, "-1.00")]),
        ] {
            hand(&GoodsReceiptPostedHandler, &ctx, event).await;
        }
        let mut broken = posted(receipt, tenant, order, &[]);
        broken.data = json!({"lines": "none"});
        hand(&GoodsReceiptPostedHandler, &ctx, broken).await;
        let shown = show().await;
        assert_eq!(shown["status"], "approved");
        assert_eq!(shown["lines"][0]["received_quantity"], "0.00");

        // Cancelled before the event arrived: the goods are counted, the order
        // stays cancelled.
        call(
            &request,
            "POST",
            &format!("{path}/cancel"),
            &token,
            None,
            None,
        )
        .await;
        let late = posted(receipt, tenant, order, &[(line, "1.00")]);
        hand(&GoodsReceiptPostedHandler, &ctx, late).await;
        let shown = show().await;
        assert_eq!(shown["status"], "cancelled");
        assert_eq!(shown["lines"][0]["received_quantity"], "1.00");
    })
    .await;
}
