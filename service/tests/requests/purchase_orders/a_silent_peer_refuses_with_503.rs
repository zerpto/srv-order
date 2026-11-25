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
async fn a_silent_peer_refuses_with_503() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let po = create(&request, &token, order_body("2026-10-10")).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());
        stubs.take_peers_down();

        let (status, _) = call(
            &request,
            "POST",
            "/v1/purchasing/orders",
            &token,
            Some(order_body("2026-10-10")),
            None,
        )
        .await;
        assert_eq!(status, 503);
        for body in [
            json!({"vendor_id": Fixture::OtherVendor.id()}),
            json!({"lines": order_body("2026-10-10")["lines"]}),
        ] {
            let (status, resp) = call(&request, "PATCH", &path, &token, Some(body), None).await;
            assert_eq!(status, 503, "{resp}");
        }

        // Nothing was stored, and what needs no peer still works.
        let (_, list) = call(&request, "GET", "/v1/purchasing/orders", &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
        assert_eq!(list["data"][0], po);
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({"notes": "x"})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        let (status, _) = call(
            &request,
            "POST",
            &format!("{path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200);
    })
    .await;
}
