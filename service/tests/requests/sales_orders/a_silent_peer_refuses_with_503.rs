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
async fn a_silent_peer_refuses_with_503() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let so = create(&request, &token, order_body(Fixture::Item, "1")).await;
        let path = format!("/v1/sales/orders/{}", so["id"].as_str().unwrap());
        stubs.take_peers_down();

        let body = order_body(Fixture::Item, "1");
        let (status, _) = call(
            &request,
            "POST",
            "/v1/sales/orders",
            &token,
            Some(body),
            None,
        )
        .await;
        assert_eq!(status, 503);
        let change = json!({"customer_id": Fixture::Customer.id()});
        assert_eq!(
            call(&request, "PATCH", &path, &token, Some(change), None)
                .await
                .0,
            503
        );
        assert_eq!(act(&request, &token, &so, "confirm").await.0, 503);

        // Nothing changed, and what needs no peer still works.
        let (_, list) = call(&request, "GET", "/v1/sales/orders", &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
        assert_eq!(list["data"][0], so);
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
        assert_eq!(act(&request, &token, &so, "cancel").await.0, 200);
    })
    .await;
}
