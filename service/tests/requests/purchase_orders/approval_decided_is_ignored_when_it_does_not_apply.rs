use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::approved_events::approved_events;
use super::create::create;
use super::decided::{decided, deliver};
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn approval_decided_is_ignored_when_it_does_not_apply() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let approval = Uuid::now_v7();
        stubs.require_approval(approval);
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
        let status_of = || async {
            call(&request, "GET", &path, &token, None, None).await.1["data"]["status"].clone()
        };

        // Another kind of document, a decision this service does not know, and
        // an event about another approval request leave the order alone.
        deliver(
            &ctx,
            decided(tenant, approval, &po, "ap_invoice", "approved"),
        )
        .await;
        deliver(
            &ctx,
            decided(tenant, approval, &po, "purchase_order", "escalated"),
        )
        .await;
        deliver(
            &ctx,
            decided(tenant, Uuid::now_v7(), &po, "purchase_order", "approved"),
        )
        .await;
        // The same order in another tenant is not this tenant's order.
        deliver(
            &ctx,
            decided(Uuid::now_v7(), approval, &po, "purchase_order", "approved"),
        )
        .await;
        // A body that cannot be read is dropped, not retried.
        let mut broken = decided(tenant, approval, &po, "purchase_order", "approved");
        broken.data = json!({"document_type": "purchase_order", "status": "approved"});
        deliver(&ctx, broken).await;
        assert_eq!(status_of().await, "pending_approval");
        assert!(approved_events(&ctx, tenant).await.is_empty());

        // An order cancelled while it waited ignores the late decision.
        call(
            &request,
            "POST",
            &format!("{path}/cancel"),
            &token,
            None,
            None,
        )
        .await;
        deliver(
            &ctx,
            decided(tenant, approval, &po, "purchase_order", "approved"),
        )
        .await;
        assert_eq!(status_of().await, "cancelled");
        assert!(approved_events(&ctx, tenant).await.is_empty());
    })
    .await;
}
