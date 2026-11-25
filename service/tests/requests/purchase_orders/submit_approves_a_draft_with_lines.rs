use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn submit_approves_a_draft_with_lines() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let po = create(&request, &token, order_body("2026-10-10")).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());
        let submit = format!("{path}/submit");

        let (status, resp) = call(&request, "POST", &submit, &token, None, Some("sub-1")).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["meta"], json!({}));
        assert_eq!(
            resp["data"]["status"], "approved",
            "no approval rule covers the order"
        );
        assert_eq!(resp["data"]["approval_id"], serde_json::Value::Null);
        assert_eq!(resp["data"]["lines"], po["lines"]);

        // A retry with the same key returns the order; without it, it is refused.
        let (status, again) = call(&request, "POST", &submit, &token, None, Some("sub-1")).await;
        assert_eq!(status, 200);
        assert_eq!(again["data"]["id"], po["id"]);
        let (status, _) = call(&request, "POST", &submit, &token, None, None).await;
        assert_eq!(status, 409);

        // A draft with no lines cannot be submitted.
        let empty = create(&request, &token, order_body("2026-10-11")).await;
        let empty_path = format!("/v1/purchasing/orders/{}", empty["id"].as_str().unwrap());
        call(
            &request,
            "PATCH",
            &empty_path,
            &token,
            Some(json!({"lines": []})),
            None,
        )
        .await;
        let (status, _) = call(
            &request,
            "POST",
            &format!("{empty_path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 422);

        let (status, _) = call(
            &request,
            "POST",
            "/v1/purchasing/orders/nonsense/submit",
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 404);
    })
    .await;
}
