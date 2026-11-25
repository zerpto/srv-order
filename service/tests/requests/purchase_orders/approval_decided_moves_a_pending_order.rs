use loco_rs::testing::prelude::*;
use sea_orm::EntityTrait;
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::handled_events};

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::approved_events::approved_events;
use super::create::create;
use super::decided::{decided, deliver};
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn approval_decided_moves_a_pending_order() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let submit_pending = |approval: Uuid| {
            let (request, token) = (&request, &token);
            let stubs = &stubs;
            async move {
                stubs.require_approval(approval);
                let po = create(request, token, order_body("2026-10-10")).await;
                let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());
                let (status, resp) = call(
                    request,
                    "POST",
                    &format!("{path}/submit"),
                    token,
                    None,
                    None,
                )
                .await;
                assert_eq!(status, 200, "{resp}");
                (po, path)
            }
        };
        let show = |path: String| {
            let (request, token) = (&request, &token);
            async move { call(request, "GET", &path, token, None, None).await.1["data"].clone() }
        };

        // Approved: the order is approved, keeps its approval id, and the event carries it.
        let approval = Uuid::now_v7();
        let (po, path) = submit_pending(approval).await;
        let event = decided(tenant, approval, &po, "purchase_order", "approved");
        deliver(&ctx, event.clone()).await;
        let shown = show(path.clone()).await;
        assert_eq!(shown["status"], "approved");
        assert_eq!(shown["approval_id"], format!("apr-{approval}"));
        let rows = approved_events(&ctx, tenant).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].payload["data"]["approval_id"],
            Value::String(approval.to_string())
        );

        // The same event again (at-least-once delivery) changes and publishes nothing.
        deliver(&ctx, event.clone()).await;
        assert_eq!(approved_events(&ctx, tenant).await.len(), 1);
        let handled = handled_events::Entity::find_by_id(Uuid::parse_str(&event.id).unwrap())
            .one(&ctx.db)
            .await
            .unwrap();
        assert!(handled.is_some(), "the envelope id is recorded");

        // Rejected: back to a draft with no approval, and nothing published.
        let approval = Uuid::now_v7();
        let (po, path) = submit_pending(approval).await;
        deliver(
            &ctx,
            decided(tenant, approval, &po, "purchase_order", "rejected"),
        )
        .await;
        let shown = show(path.clone()).await;
        assert_eq!(shown["status"], "draft");
        assert_eq!(shown["approval_id"], Value::Null);
        assert_eq!(approved_events(&ctx, tenant).await.len(), 1);

        // A rejected order can be submitted again and ask for a new approval.
        let again = Uuid::now_v7();
        stubs.require_approval(again);
        let (status, resp) = call(
            &request,
            "POST",
            &format!("{path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "pending_approval");
        assert_eq!(resp["data"]["approval_id"], format!("apr-{again}"));
    })
    .await;
}
