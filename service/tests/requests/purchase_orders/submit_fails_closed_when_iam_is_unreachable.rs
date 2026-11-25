use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::approved_events::approved_events;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn submit_fails_closed_when_iam_is_unreachable() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let po = create(&request, &token, order_body("2026-10-10")).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());
        stubs.take_approvals_down();

        let (status, resp) = call(
            &request,
            "POST",
            &format!("{path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 503, "{resp}");

        // The order is still a draft, nothing was published, and it can go on later.
        let (_, shown) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(shown["data"]["status"], "draft");
        assert_eq!(shown["data"]["approval_id"], serde_json::Value::Null);
        assert!(approved_events(&ctx, tenant).await.is_empty());
    })
    .await;
}
