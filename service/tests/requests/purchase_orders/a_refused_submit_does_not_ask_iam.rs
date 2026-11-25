use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::purchase_orders::Status};

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;
use super::order_body::order_body;
use super::set_status::set_status;

#[tokio::test]
#[serial]
async fn a_refused_submit_does_not_ask_iam() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        stubs.require_approval(Uuid::now_v7());
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));

        // No lines.
        let empty = create(&request, &token, order_body("2026-10-10")).await;
        let path = format!("/v1/purchasing/orders/{}", empty["id"].as_str().unwrap());
        call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({"lines": []})),
            None,
        )
        .await;
        let (status, _) = call(
            &request,
            "POST",
            &format!("{path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 422);

        // Not a draft.
        let po = create(&request, &token, order_body("2026-10-10")).await;
        set_status(&ctx, &po, Status::Cancelled).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());
        let (status, _) = call(
            &request,
            "POST",
            &format!("{path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 409);

        assert!(stubs.approval_requests().is_empty());
    })
    .await;
}
