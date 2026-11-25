use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::act::act;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn confirm_needs_enough_stock_for_stocked_items() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let big = create(&request, &token, order_body(Fixture::Item, "8")).await;

        // No stock yet: the order stays a draft.
        let (status, _) = act(&request, &token, &big, "confirm").await;
        assert_eq!(status, 422);
        let path = format!("/v1/sales/orders/{}", big["id"].as_str().unwrap());
        let (_, now) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(now["data"]["status"], "draft");

        stubs.set_on_hand("10.00");
        let (status, resp) = act(&request, &token, &big, "confirm").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["meta"], json!({}));
        assert_eq!(resp["data"]["status"], "confirmed");
        let (status, _) = act(&request, &token, &big, "confirm").await;
        assert_eq!(status, 409);

        // 8 of the 10 are promised, so only 2 are left.
        let more = create(&request, &token, order_body(Fixture::Item, "5")).await;
        assert_eq!(act(&request, &token, &more, "confirm").await.0, 422);
        // Two lines of one item count together.
        let mut two_lines = order_body(Fixture::Item, "2");
        two_lines["lines"] = json!([
            {"item_id": Fixture::Item.id(), "description": "a", "quantity": "2", "unit_price": "1"},
            {"item_id": Fixture::Item.id(), "description": "b", "quantity": "1", "unit_price": "1"},
        ]);
        let two_lines = create(&request, &token, two_lines).await;
        assert_eq!(act(&request, &token, &two_lines, "confirm").await.0, 422);
        // A service is never checked.
        let service = create(&request, &token, order_body(Fixture::ServiceItem, "1000")).await;
        assert_eq!(act(&request, &token, &service, "confirm").await.0, 200);

        // Cancelling the first order frees its stock.
        assert_eq!(act(&request, &token, &big, "cancel").await.0, 200);
        assert_eq!(act(&request, &token, &more, "confirm").await.0, 200);

        // A draft with no lines cannot be confirmed.
        let empty = create(&request, &token, order_body(Fixture::ServiceItem, "1")).await;
        let empty_path = format!("/v1/sales/orders/{}", empty["id"].as_str().unwrap());
        call(
            &request,
            "PATCH",
            &empty_path,
            &token,
            Some(json!({"lines": []})),
            None,
        )
        .await;
        assert_eq!(act(&request, &token, &empty, "confirm").await.0, 422);
    })
    .await;
}
