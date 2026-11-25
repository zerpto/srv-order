use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::purchase_orders::Status};

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;
use super::order_body::order_body;
use super::set_status::set_status;

#[tokio::test]
#[serial]
async fn cancel_stops_an_order_nothing_was_received_against() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let cancel = |order: Value, key: Option<&'static str>| {
            let (request, token) = (&request, &token);
            async move {
                let path = format!(
                    "/v1/purchasing/orders/{}/cancel",
                    order["id"].as_str().unwrap()
                );
                call(request, "POST", &path, token, None, key).await
            }
        };

        // A draft, and an approved order.
        let draft = create(&request, &token, order_body("2026-10-10")).await;
        let (status, resp) = cancel(draft.clone(), Some("c-1")).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "cancelled");
        let (status, again) = cancel(draft.clone(), Some("c-1")).await;
        assert_eq!(status, 200, "a retry with the same key");
        assert_eq!(again["data"]["id"], draft["id"]);
        let (status, _) = cancel(draft, None).await;
        assert_eq!(status, 409);

        for from in [Status::Approved, Status::PendingApproval] {
            let po = create(&request, &token, order_body("2026-10-10")).await;
            set_status(&ctx, &po, from).await;
            let (status, resp) = cancel(po, None).await;
            assert_eq!(status, 200, "{from:?}: {resp}");
            assert_eq!(resp["data"]["status"], "cancelled");
        }

        // Goods came in: close it instead. A closed order stays closed.
        for (from, words) in [
            (Status::PartiallyReceived, "close it instead"),
            (Status::Received, "close it instead"),
            (Status::Closed, "closed or already cancelled"),
        ] {
            let po = create(&request, &token, order_body("2026-10-10")).await;
            set_status(&ctx, &po, from).await;
            let (status, resp) = cancel(po, None).await;
            assert_eq!(status, 409, "{from:?}");
            assert!(resp["error"].to_string().contains(words), "{resp}");
        }
        let missing = json!({"id": "po-00000000-0000-0000-0000-000000000000"});
        let (status, _) = cancel(missing, None).await;
        assert_eq!(status, 404);
    })
    .await;
}
