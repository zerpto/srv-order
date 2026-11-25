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
async fn close_ends_an_order_that_will_not_be_completed() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let close = |order: Value, key: Option<&'static str>| {
            let (request, token) = (&request, &token);
            async move {
                let path = format!(
                    "/v1/purchasing/orders/{}/close",
                    order["id"].as_str().unwrap()
                );
                call(request, "POST", &path, token, None, key).await
            }
        };

        for from in [Status::Approved, Status::PartiallyReceived] {
            let po = create(&request, &token, order_body("2026-10-10")).await;
            set_status(&ctx, &po, from).await;
            let lines = po["lines"].clone();
            let (status, resp) = close(po, Some("x-1")).await;
            assert_eq!(status, 200, "{from:?}: {resp}");
            assert_eq!(resp["data"]["status"], "closed");
            assert_eq!(resp["data"]["lines"], lines, "the lines are kept");
        }

        for from in [
            Status::Draft,
            Status::PendingApproval,
            Status::Received,
            Status::Closed,
            Status::Cancelled,
        ] {
            let po = create(&request, &token, order_body("2026-10-10")).await;
            set_status(&ctx, &po, from).await;
            let (status, _) = close(po, None).await;
            assert_eq!(status, 409, "{from:?}");
        }
        let (status, _) = close(json!({"id": "nonsense"}), None).await;
        assert_eq!(status, 404);
    })
    .await;
}
