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
async fn goods_receipt_posted_counts_what_arrived() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let mut body = order_body("2026-10-10");
        body["lines"] = json!([
            {"description": "a", "quantity": "10", "unit_price": "1", "account_id": Fixture::ExpenseAccount.id()},
            {"description": "b", "quantity": "2", "unit_price": "1", "account_id": Fixture::ExpenseAccount.id()},
        ]);
        let po = create(&request, &token, body).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());
        call(&request, "POST", &format!("{path}/submit"), &token, None, None).await;
        let order = plain(IdKind::PurchaseOrder, &po["id"]);
        let first = plain(IdKind::PurchaseOrderLine, &po["lines"][0]["id"]);
        let second = plain(IdKind::PurchaseOrderLine, &po["lines"][1]["id"]);
        let show = || async {
            call(&request, "GET", &path, &token, None, None).await.1["data"].clone()
        };

        // Part of the first line, delivered twice by the broker: counted once.
        let event = posted("goods_receipt.posted", tenant, order, &[(first, "4.00")]);
        hand(&GoodsReceiptPostedHandler, &ctx, event.clone()).await;
        hand(&GoodsReceiptPostedHandler, &ctx, event).await;
        let shown = show().await;
        assert_eq!(shown["status"], "partially_received");
        assert_eq!(shown["lines"][0]["received_quantity"], "4.00");
        assert_eq!(shown["lines"][1]["received_quantity"], "0.00");
        let (status, resp) =
            call(&request, "POST", &format!("{path}/cancel"), &token, None, None).await;
        assert_eq!(status, 409, "{resp}");

        // Two receipts at the same time: both count.
        let one = posted("goods_receipt.posted", tenant, order, &[(first, "6.00")]);
        let other = posted("goods_receipt.posted", tenant, order, &[(second, "2.00")]);
        tokio::join!(
            hand(&GoodsReceiptPostedHandler, &ctx, one),
            hand(&GoodsReceiptPostedHandler, &ctx, other),
        );
        let shown = show().await;
        assert_eq!(shown["status"], "received");
        assert_eq!(shown["lines"][0]["received_quantity"], "10.00");
        assert_eq!(shown["lines"][1]["received_quantity"], "2.00");
        for action in ["cancel", "close"] {
            let (status, resp) =
                call(&request, "POST", &format!("{path}/{action}"), &token, None, None).await;
            assert_eq!(status, 409, "{action}: {resp}");
        }
    })
    .await;
}
