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
async fn permissions_and_tenant_isolation() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let so = create(&request, &token, order_body(Fixture::ServiceItem, "1")).await;
        let path = format!("/v1/sales/orders/{}", so["id"].as_str().unwrap());

        // A reader in another tenant sees nothing and changes nothing.
        let reader = token_for(&ctx, Fixture::Reader, Some(Uuid::now_v7()));
        let (status, list) = call(&request, "GET", "/v1/sales/orders", &reader, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(
            list["meta"]["pagination"]["total_items"], 0,
            "another tenant's orders"
        );
        assert_eq!(
            call(&request, "GET", &path, &reader, None, None).await.0,
            404
        );
        for (method, target, body) in [
            (
                "POST",
                "/v1/sales/orders".to_string(),
                Some(order_body(Fixture::ServiceItem, "1")),
            ),
            ("PATCH", path.clone(), Some(json!({"notes": "x"}))),
            ("POST", format!("{path}/confirm"), None),
            ("POST", format!("{path}/cancel"), None),
        ] {
            let (status, resp) = call(&request, method, &target, &reader, body, None).await;
            assert_eq!(status, 403, "{method} {target}: {resp}");
        }

        // An owner of another tenant cannot reach the order either.
        let stranger = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        for action in ["confirm", "cancel"] {
            assert_eq!(
                act(&request, &stranger, &so, action).await.0,
                404,
                "{action}"
            );
        }
        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            &stranger,
            Some(json!({"notes": "x"})),
            None,
        )
        .await;
        assert_eq!(status, 404);

        let outsider = token_for(&ctx, Fixture::Outsider, Some(tenant));
        let (status, _) = call(&request, "GET", "/v1/sales/orders", &outsider, None, None).await;
        assert_eq!(status, 403);
        let newcomer = token_for(&ctx, Fixture::Owner, None);
        let (status, _) = call(&request, "GET", "/v1/sales/orders", &newcomer, None, None).await;
        assert_eq!(status, 403);
        assert_eq!(request.get("/v1/sales/orders").await.status_code(), 401);
    })
    .await;
}
