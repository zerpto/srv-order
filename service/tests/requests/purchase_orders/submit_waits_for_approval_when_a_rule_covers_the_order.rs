use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::approved_events::approved_events;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn submit_waits_for_approval_when_a_rule_covers_the_order() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let approval = Uuid::now_v7();
        stubs.require_approval(approval);
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let po = create(&request, &token, order_body("2026-10-10")).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());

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
        assert_eq!(resp["data"]["approval_id"], format!("apr-{approval}"));

        // IAM was asked once, with plain ids and a decimal string.
        let asked = stubs.approval_requests();
        assert_eq!(asked.len(), 1);
        let ask = &asked[0];
        assert_eq!(ask.tenant_id, tenant.to_string());
        assert_eq!(ask.document_type, 1, "DOCUMENT_TYPE_PURCHASE_ORDER");
        assert_eq!(
            format!("po-{}", ask.document_id),
            po["id"].as_str().unwrap().to_string()
        );
        assert_eq!(ask.document_number, po["number"].as_str().unwrap());
        assert_eq!(ask.amount, po["total"].as_str().unwrap());
        assert_eq!(ask.currency, "IDR");
        assert_eq!(ask.requested_by, Fixture::Owner.uuid().to_string());

        // The order is stored as pending, and nothing is published yet.
        let (_, shown) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(shown["data"]["status"], "pending_approval");
        assert_eq!(shown["data"]["approval_id"], format!("apr-{approval}"));
        assert!(approved_events(&ctx, tenant).await.is_empty());

        // It can no longer be edited or submitted again.
        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({"notes": "x"})),
            None,
        )
        .await;
        assert_eq!(status, 409);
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
        assert_eq!(
            stubs.approval_requests().len(),
            1,
            "a refused submit does not ask IAM"
        );

        // Cancelling a pending order needs no call to IAM and publishes nothing.
        let (status, resp) = call(
            &request,
            "POST",
            &format!("{path}/cancel"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "cancelled");
        assert_eq!(stubs.approval_requests().len(), 1);
        assert!(approved_events(&ctx, tenant).await.is_empty());
    })
    .await;
}
